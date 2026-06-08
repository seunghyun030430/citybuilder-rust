use bevy::prelude::*;

use super::ButtonTone;

pub(super) fn button_background(tone: ButtonTone) -> Color {
    match tone {
        ButtonTone::Primary => accent(),
        ButtonTone::Danger => Color::srgba(1.0, 0.48, 0.48, 0.18),
        ButtonTone::Disabled => Color::srgba(0.11, 0.19, 0.25, 0.46),
        ButtonTone::Selected => Color::srgba(0.14, 0.33, 0.42, 0.96),
        ButtonTone::Normal => Color::srgba(0.11, 0.19, 0.25, 0.9),
    }
}

pub(super) fn hover_background(tone: ButtonTone) -> Color {
    match tone {
        ButtonTone::Primary => accent(),
        ButtonTone::Danger => Color::srgba(1.0, 0.48, 0.48, 0.26),
        ButtonTone::Disabled => button_background(tone),
        ButtonTone::Selected => Color::srgba(0.18, 0.4, 0.52, 0.96),
        ButtonTone::Normal => hover_bg(),
    }
}

pub(super) fn button_border(tone: ButtonTone) -> Color {
    match tone {
        ButtonTone::Primary => accent(),
        ButtonTone::Danger => Color::srgba(1.0, 0.48, 0.48, 0.34),
        ButtonTone::Disabled => Color::srgba(0.51, 0.67, 0.78, 0.12),
        ButtonTone::Selected => border_focus(),
        ButtonTone::Normal => border_soft(),
    }
}

pub(super) fn button_text_color(tone: ButtonTone) -> Color {
    match tone {
        ButtonTone::Primary => Color::srgb(0.02, 0.08, 0.13),
        ButtonTone::Danger => danger(),
        ButtonTone::Disabled => Color::srgba(0.91, 0.95, 0.97, 0.38),
        ButtonTone::Selected | ButtonTone::Normal => text_primary(),
    }
}

pub(super) fn panel_bg() -> Color {
    Color::srgba(0.04, 0.09, 0.14, 0.9)
}

pub(super) fn card_bg() -> Color {
    Color::srgba(0.09, 0.16, 0.22, 0.86)
}

pub(super) fn hover_bg() -> Color {
    Color::srgba(0.16, 0.27, 0.36, 0.96)
}

pub(super) fn border_soft() -> Color {
    Color::srgba(0.51, 0.67, 0.78, 0.22)
}

pub(super) fn border_strong() -> Color {
    Color::srgba(0.53, 0.71, 0.82, 0.28)
}

pub(super) fn border_focus() -> Color {
    Color::srgba(0.38, 0.78, 0.91, 0.62)
}

pub(super) fn accent() -> Color {
    Color::srgb(0.37, 0.82, 0.95)
}

pub(super) fn success() -> Color {
    Color::srgb(0.43, 0.91, 0.65)
}

pub(super) fn danger() -> Color {
    Color::srgb(1.0, 0.48, 0.48)
}

pub(super) fn text_primary() -> Color {
    Color::srgb(0.97, 0.98, 1.0)
}

pub(super) fn text_secondary() -> Color {
    Color::srgb(0.74, 0.82, 0.87)
}

pub(super) fn text_label() -> Color {
    Color::srgb(0.56, 0.7, 0.79)
}
