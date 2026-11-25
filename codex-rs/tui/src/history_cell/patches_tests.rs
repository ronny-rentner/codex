use super::*;
use pretty_assertions::assert_eq;

#[test]
fn patch_approval_is_visible_in_every_transcript_view_and_clears_on_resolution() {
    let patch = new_patch_event(
        HashMap::from([(
            PathBuf::from("sample.txt"),
            FileChange::Add {
                content: "new content\n".repeat(80),
            },
        )]),
        Path::new("."),
    )
    .with_activity_id("edit".into());
    let pending = PatchApprovalState::Pending(Some(crate::key_hint::ShortcutHint::Single(
        crate::key_hint::plain(crossterm::event::KeyCode::F(6)),
    )));
    for (state, expected) in [
        (pending, "Awaiting approval · f6 to review"),
        (PatchApprovalState::Resolved, "Added sample.txt"),
        (pending, "Awaiting approval · f6 to review"),
        (PatchApprovalState::Declined, "Edit declined"),
    ] {
        patch.update_approval(Some("edit"), state, /*visible_rows*/ 20);
        for (lines, repeated) in [
            (patch.display_lines(80), true),
            (visible_lines(patch.compact_hyperlink_lines(80)), false),
            (visible_lines(patch.transcript_hyperlink_lines(80)), true),
            (patch.raw_lines(), true),
        ] {
            if state == pending {
                assert!(lines[0].to_string().contains(expected));
                assert_eq!(
                    lines.last().unwrap().to_string() == "⚠ Awaiting approval · f6 to review",
                    repeated
                );
            }
            let text = Text::from(lines).to_string();
            assert!(text.contains(expected), "{text}");
            assert!(text.contains("sample.txt"), "{text}");
            assert!(text.contains("new content"), "{text}");
            assert_eq!(text.contains("Awaiting approval"), state == pending);
        }
    }
    patch.update_approval(
        Some("edit"),
        PatchApprovalState::Resolved,
        /*visible_rows*/ 20,
    );
    assert!(
        Text::from(patch.display_lines(80))
            .to_string()
            .contains("Edit declined")
    );
}

#[test]
fn patch_approval_footer_only_repeats_when_the_diff_exceeds_visible_rows() {
    for content in ["one line\n".to_owned(), "many lines\n".repeat(80)] {
        let patch = new_patch_event(
            HashMap::from([(
                PathBuf::from("sample.txt"),
                FileChange::Add {
                    content: content.clone(),
                },
            )]),
            Path::new("."),
        )
        .with_activity_id("edit".into());
        patch.update_approval(
            Some("edit"),
            PatchApprovalState::Pending(None),
            /*visible_rows*/ 20,
        );
        let text = Text::from(patch.display_lines(80)).to_string();
        assert_eq!(
            text.matches("Awaiting approval").count(),
            if content == "one line\n" { 1 } else { 2 }
        );
        patch.set_approval_visible_rows(100);
        let text = Text::from(patch.display_lines(80)).to_string();
        assert_eq!(text.matches("Awaiting approval").count(), 1);
    }
}

#[test]
fn compact_patches_retain_full_changes_and_failure_details() {
    let patch = new_patch_event(
        HashMap::from([
            (
                PathBuf::from("new.txt"),
                FileChange::Add {
                    content: "one\ntwo\nthree\nfour\nfive\n".into(),
                },
            ),
            (
                PathBuf::from("existing.txt"),
                FileChange::Update {
                    unified_diff: "@@ -1,3 +1,3 @@\n context\n-before\n+after\n tail\n".into(),
                    move_path: None,
                },
            ),
        ]),
        Path::new("."),
    );
    assert_eq!(patch.tool_call_labels(), ["Edited files"]);
    let failure = new_patch_apply_failure("first\nsecond\nthird\nfourth diagnostic".into());
    let missing = new_patch_apply_failure(String::new());
    let mut snapshots = Vec::new();
    for (label, cell) in [
        ("patch", &patch as &dyn HistoryCell),
        ("failure", &failure),
        ("missing diagnostics", &missing),
    ] {
        let compact = visible_lines(cell.compact_hyperlink_lines(/*width*/ 40));
        let full = visible_lines(cell.transcript_hyperlink_lines(/*width*/ 40));
        snapshots.push(format!(
            "{label}\nCompact\n{}\nFull\n{}",
            Text::from(compact),
            Text::from(full)
        ));
    }
    insta::assert_snapshot!(snapshots.join("\n\n"));
}

#[test]
fn viewed_image_retains_original_path_in_details() {
    for path in [
        "/workspace/assets/example.png",
        r"C:\workspace\assets\example.png",
    ] {
        let cell =
            new_view_image_tool_call("view".to_string(), LegacyAppPathString::from_string(path));
        assert_eq!(
            cell.display_lines(/*width*/ 80)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec!["• Viewed image example.png"]
        );
        assert_eq!(
            cell.raw_lines(),
            vec![Line::from(format!("Viewed image {path}"))]
        );
        assert_eq!(
            cell.transcript_lines(/*width*/ 200)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec![format!("• Viewed image {path}")]
        );
    }
}

#[test]
fn viewed_image_narrow_summary() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("very-long-screenshot #5.png");
    image::RgbaImage::new(1, 1).save(&path).unwrap();
    let url = Url::from_file_path(path.canonicalize().unwrap()).unwrap();
    let mut cell = new_view_image_tool_call("view".into(), LegacyAppPathString::from_path(&path));
    cell.link_local_image();
    let compact = cell.compact_hyperlink_lines(/*width*/ 32);
    let expanded = cell.expanded_hyperlink_lines(u16::MAX);
    for row in [&compact[0], &expanded[0]] {
        let [link] = row.hyperlinks.as_slice() else {
            panic!("expected one image link")
        };
        assert_eq!(
            (link.columns.clone(), link.terminal_destination()),
            (15..row.width(), Some(url.to_string()))
        );
    }
    insta::assert_snapshot!(compact[0].line.to_string());
}

#[test]
fn failed_patch_keeps_diagnostics_beyond_the_legacy_preview() {
    let diagnostics = (1..=12)
        .map(|line| format!("diagnostic line {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let cell = new_patch_apply_failure(diagnostics.clone());
    assert_eq!(
        cell.raw_lines(),
        std::iter::once(Line::from("Failed to apply patch"))
            .chain(diagnostics.lines().map(|line| Line::from(line.to_owned())))
            .collect::<Vec<_>>()
    );
}
