use super::*;

// ── Modal ─────────────────────────────────────────────────────────────────────

/// Render a blocking confirmation modal centred over `area`.
///
/// The modal clears whatever is behind it, draws a double-border box with a
/// title, a body message, and a key-hint footer.
pub fn render_modal(frame: &mut Frame, area: Rect, modal: &Modal, theme: &Theme) {
    render_modal_for(frame, area, modal, theme, false);
}

/// Like [`render_modal`], but words delete confirmations as "move to trash"
/// when `to_trash` is set (see [`crate::AppOptions::use_trash`]).
pub fn render_modal_for(
    frame: &mut Frame,
    area: Rect,
    modal: &Modal,
    theme: &Theme,
    to_trash: bool,
) {
    if area.is_empty() {
        return;
    }
    use tui_dialogs::{Dialog, DialogTheme, Size};
    let dialog_theme = DialogTheme::default()
        .accent(theme.brand)
        .foreground(theme.fg)
        .muted(theme.dim)
        .background(super::popup_bg(theme));
    let key = |k: &'static str| {
        Span::styled(
            k,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )
    };
    let dim = |t: &'static str| Span::styled(t, Style::default().fg(theme.dim));
    let hint = Line::from(vec![
        key("y"),
        dim("  confirm    "),
        key("any key"),
        dim("  cancel"),
    ]);
    let bold = Style::default().fg(theme.fg).add_modifier(Modifier::BOLD);
    let base = |title: &'static str| {
        Dialog::new(title)
            .theme(dialog_theme)
            .border_type(BorderType::Double)
            .body_alignment(Alignment::Center)
            .message_style(bold)
            .hint(hint.clone())
            .width(Size::Auto)
            .min_width(40)
            .max_width(area.width.saturating_sub(4).max(1))
    };

    let dialog = match modal {
        Modal::MultiDelete { paths } => {
            // Show up to 6 file names, then a "+ N more" note.
            const MAX_SHOWN: usize = 6;
            let count = paths.len();
            let mut lines: Vec<Line> = paths
                .iter()
                .take(MAX_SHOWN)
                .map(|p| {
                    let name = p.file_name().unwrap_or_default().to_string_lossy();
                    Line::from(vec![
                        Span::styled("◆ ", Style::default().fg(theme.brand)),
                        Span::styled(name.to_string(), Style::default().fg(theme.accent)),
                    ])
                })
                .collect();
            if count > MAX_SHOWN {
                lines.push(Line::styled(
                    format!("… and {} more", count - MAX_SHOWN),
                    Style::default().fg(theme.dim),
                ));
            }
            base(if to_trash {
                " Move to Trash "
            } else {
                " Confirm Multi-Delete "
            })
            .message(if to_trash {
                format!("Move {count} item(s) to trash?")
            } else {
                format!("Delete {count} item(s)?")
            })
            .lines(lines)
            .min_width(44)
        }
        Modal::Delete { path } => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if to_trash {
                base(" Move to Trash ").message(format!("Move '{name}' to trash?"))
            } else {
                base(" Confirm Delete ").message(format!("Delete '{name}' ?"))
            }
        }
        Modal::Overwrite { dst, .. } => base(" Confirm Overwrite ").message(format!(
            "'{}' already exists. Overwrite?",
            dst.file_name().unwrap_or_default().to_string_lossy()
        )),
    };
    frame.render_widget(&dialog, area);
}
