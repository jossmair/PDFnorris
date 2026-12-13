//! Isolated native-edit probe. Its output contains geometry/status, never source text or names.
use pdfnorris::document::Editor;
use serde_json::{Value, json};
use std::path::Path;

/// Exercise a real correction without logging the document's words. Prefer
/// letters of similar width already present in the same paragraph.
fn correction(text: &str) -> Option<String> {
    for pair in ["ae", "eo", "nu", "pr", "il", "bd", "st", "on", "ta"] {
        let (from, to) = pair.split_at(1);
        if text.contains(from) && text.contains(to) {
            return Some(text.replacen(from, to, 1));
        }
    }
    None
}

// Repeat a short word already available in the source font. This tests
// additional width without introducing a dictionary or recording private text.
fn insertion(text: &str) -> Option<String> {
    let word = text
        .split_whitespace()
        .find(|w| (2..=6).contains(&w.chars().count()) && w.chars().all(char::is_alphabetic))?;
    let at = text.find(' ')? + 1;
    let mut draft = text.to_owned();
    draft.insert_str(at, &format!("{word} "));
    Some(draft)
}

fn exercise(source: &Path, output: &Path, operation: &str) -> Result<Value, String> {
    // An existing directory is refused, including the source's own directory.
    std::fs::create_dir(output).map_err(|e| e.to_string())?;
    let mut editor = Editor::open(source)?;
    let original = editor.bytes.clone();
    let mut candidate = None;
    for page in 0..editor.info.pages.len().min(3) {
        match editor.blocks(page) {
            Ok(blocks) => {
                for (index, block) in blocks.iter().enumerate() {
                    if block.invisible || block.text.trim().is_empty() {
                        continue;
                    }
                    let draft = if matches!(operation, "text" | "insert") {
                        if block.editor_text.len() > 2048
                            || block.editor_text.split_whitespace().count() < 3
                        {
                            continue;
                        }
                        let Some(value) = (if operation == "insert" {
                            insertion(&block.editor_text)
                        } else {
                            correction(&block.editor_text)
                        }) else {
                            continue;
                        };
                        Some(value)
                    } else {
                        None
                    };
                    candidate = Some((page, index, block.rect, draft));
                    break;
                }
                if candidate.is_some() {
                    break;
                }
            }
            Err(_) => {
                return Ok(
                    json!({"status":"refused_inventory", "unchanged":editor.bytes == original}),
                );
            }
        }
    }
    let Some((page, index, rect, draft)) = candidate else {
        let reason = if matches!(operation, "text" | "insert") {
            "no_eligible_text_sample"
        } else {
            "no_native_editable_text"
        };
        return Ok(json!({"status":"not_applicable", "reason":reason}));
    };
    let geometry = &editor.info.pages[page];
    let mut mask = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    for (x, y) in [
        (rect[0], rect[1]),
        (rect[0], rect[3]),
        (rect[2], rect[1]),
        (rect[2], rect[3]),
    ] {
        for (dx, dy) in [(0., 0.), (3., 2.)] {
            if matches!(operation, "text" | "insert") && dx != 0. {
                continue;
            }
            let p = geometry.user_to_view((x + dx) as f32, (y + dy) as f32);
            mask = [
                mask[0].min(p[0]),
                mask[1].min(p[1]),
                mask[2].max(p[0]),
                mask[3].max(p[1]),
            ];
        }
    }
    let result = match operation {
        "text" | "insert" => editor.rewrite(page, index, draft.as_deref(), &Default::default()),
        "move" => editor.move_block(page, index, [3., 2.]),
        "delete" => editor.delete_text_block(page, index),
        _ => return Err("Unknown operation".into()),
    };
    if let Err(message) = result {
        let category = if message.contains("ne contient pas tous") {
            "missing_font"
        } else if message.contains("recouvrirait") {
            "overlap"
        } else if message.contains("clipping") {
            "clipping"
        } else {
            "other"
        };
        return Ok(
            json!({"status":"refused_edit", "category":category, "unchanged":editor.bytes==original, "undo_unchanged":!editor.can_undo()}),
        );
    }
    let modified = editor.bytes.clone();
    editor.undo()?;
    if editor.bytes != original {
        return Err("undo_mismatch".into());
    }
    editor.redo()?;
    if editor.bytes != modified {
        return Err("redo_mismatch".into());
    }
    editor.save(&output.join("result.pdf"))?;
    drop(editor);
    let reopened = Editor::open(&output.join("result.pdf"))?;
    let extracted = reopened.text(page)?;
    let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let (text_matches, words_match) = if let Some(expected) = draft {
        let all = reopened
            .blocks(page)?
            .into_iter()
            .map(|b| b.editor_text)
            .collect::<Vec<_>>()
            .join(" ");
        let words = |s: &str| format!(" {} ", s.split_whitespace().collect::<Vec<_>>().join(" "));
        (
            Some(compact(&all).contains(&compact(&expected))),
            Some(words(&all).contains(&words(&expected))),
        )
    } else {
        (None, None)
    };
    Ok(
        json!({"status":"ok", "text_matches":text_matches,"words_match":words_match, "page":page, "mask_view":mask, "pages":reopened.info.pages.len(), "undo_exact":true, "redo_exact":true, "reopened":true, "characters_after":extracted.plain_text().chars().count()}),
    )
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        eprintln!("Usage: fidelity_probe source.pdf new-output-directory move|delete|text|insert");
        std::process::exit(2);
    }
    let started = std::time::Instant::now();
    let result = pdfnorris::document::guarded(|| {
        exercise(
            Path::new(&args[0]),
            Path::new(&args[1]),
            &args[2].to_string_lossy(),
        )
    });
    let mut report = result.unwrap_or_else(|_| json!({"status":"error"}));
    report["seconds"] = json!(started.elapsed().as_secs_f64());
    println!("{report}");
}
