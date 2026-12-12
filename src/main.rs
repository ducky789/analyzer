mod colors;

use owo_colors::OwoColorize;
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, exit};
use terminal_size::{Width, terminal_size};

/// Fallback color for languages that have no color in Linguist.
const DEFAULT_COLOR: (u8, u8, u8) = (204, 204, 204);

#[derive(Debug, Clone)]
struct Lang {
    name: String,
    color: (u8, u8, u8),
    bytes: usize,
    lines: usize,
}

impl Lang {
    fn percent(&self, total: usize) -> f32 {
        if total == 0 {
            return 0.0;
        }
        (self.bytes as f32 / total as f32) * 100.0
    }
}

/// Count lines the same way as `str::lines`, but without requiring UTF-8.
fn count_lines(content: &[u8]) -> usize {
    if content.is_empty() {
        return 0;
    }
    let newlines = content.iter().filter(|&&b| b == b'\n').count();
    newlines + usize::from(content.last() != Some(&b'\n'))
}

/// Run GitHub Linguist on a git repository and return its per-language breakdown.
///
/// The executable is taken from `ANALYZER_LINGUIST`, falling back to `github-linguist` on PATH.
fn run_linguist(target_dir: &str) -> Result<Vec<Lang>, String> {
    let linguist = env::var("ANALYZER_LINGUIST").unwrap_or_else(|_| "github-linguist".into());
    let output = Command::new(&linguist)
        .args(["--breakdown", "--json", target_dir])
        .output()
        .map_err(|e| format!("failed to run `{linguist}`: {e} (is github-linguist installed?)"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first = stderr.lines().next().unwrap_or("").trim();
        return Err(format!(
            "github-linguist failed (the target must be the root of a git repository with at least one commit): {first}"
        ));
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("failed to parse github-linguist output: {e}"))?;
    let obj = json
        .as_object()
        .ok_or("unexpected github-linguist output")?;

    let root = Path::new(target_dir);
    let mut langs = Vec::with_capacity(obj.len());
    for (name, info) in obj {
        let bytes = info["size"].as_u64().unwrap_or(0) as usize;
        let lines = info["files"]
            .as_array()
            .map(|files| {
                files
                    .iter()
                    .filter_map(|f| f.as_str())
                    .filter_map(|f| fs::read(root.join(f)).ok())
                    .map(|c| count_lines(&c))
                    .sum()
            })
            .unwrap_or(0);
        langs.push(Lang {
            color: colors::language_color(name).unwrap_or(DEFAULT_COLOR),
            name: name.clone(),
            bytes,
            lines,
        });
    }
    Ok(langs)
}

fn format_thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let target_dir = if args.len() > 1 { &args[1] } else { "." };

    println!("\nAnalyzing project: {}\n", target_dir.bright_cyan());

    let mut langs = match run_linguist(target_dir) {
        Ok(langs) => langs,
        Err(e) => {
            eprintln!("{} {e}", "error:".red().bold());
            exit(1);
        }
    };

    if langs.is_empty() {
        println!("⚠️  No supported language files found in this directory.");
        return;
    }

    // ソート: バイト数の多い順
    langs.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));

    let total_bytes: usize = langs.iter().map(|l| l.bytes).sum();

    // ターミナルの横幅を取得（デフォルトは80）
    let bar_width = if let Some((Width(w), _)) = terminal_size() {
        w as usize
    } else {
        80
    };

    // 上段: プログレスバー
    let mut total_cols = 0;
    let mut bar_segments: Vec<(usize, (u8, u8, u8))> = Vec::new();

    // 各言語の幅を計算
    for (i, lang) in langs.iter().enumerate() {
        let percent = lang.percent(total_bytes);
        let cols = if i == langs.len() - 1 {
            // 最後の言語は残りの幅を使う（丸め誤差を吸収）
            bar_width.saturating_sub(total_cols)
        } else {
            ((percent / 100.0) * bar_width as f32).round() as usize
        };
        total_cols += cols;
        bar_segments.push((cols, lang.color));
    }

    // バーを描画
    for (cols, color) in bar_segments {
        for _ in 0..cols {
            print!("{}", "■".truecolor(color.0, color.1, color.2));
        }
    }
    println!();

    // 下段: 言語リスト
    for lang in &langs {
        let percent = lang.percent(total_bytes);
        print!(
            "{}",
            "●".truecolor(lang.color.0, lang.color.1, lang.color.2)
        );
        print!(" {}", lang.name.white());
        let pad = 15usize.saturating_sub(lang.name.len());
        print!("{}", " ".repeat(pad));
        print!("{}", format!("{:>6.1}%", percent).bold());
        println!(
            "  {}",
            format!("({} lines)", format_thousands(lang.lines))
        );
    }

    let total_lines: usize = langs.iter().map(|l| l.lines).sum();
    println!(
        "\n{}",
        format!("Total: {} lines", format_thousands(total_lines)).bright_green()
    );
}

#[cfg(test)]
mod tests {
    use super::{count_lines, format_thousands};

    #[test]
    fn counts_lines_like_str_lines() {
        assert_eq!(count_lines(b""), 0);
        assert_eq!(count_lines(b"a"), 1);
        assert_eq!(count_lines(b"a\n"), 1);
        assert_eq!(count_lines(b"a\nb"), 2);
        assert_eq!(count_lines(b"\n\n"), 2);
    }

    #[test]
    fn formats_with_commas() {
        assert_eq!(format_thousands(0), "0");
        assert_eq!(format_thousands(999), "999");
        assert_eq!(format_thousands(1000), "1,000");
        assert_eq!(format_thousands(190265), "190,265");
        assert_eq!(format_thousands(1234567), "1,234,567");
    }
}
