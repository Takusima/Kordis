use crate::AppWindow;

fn parse_six_digit_hex(value: &str) -> Option<(u8, u8, u8)> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((red, green, blue))
}

fn adjust_rgb(rgb: (u8, u8, u8), amount: f32) -> (u8, u8, u8) {
    let adjust = |channel: u8| {
        if amount >= 0.0 {
            channel as f32 + (255.0 - channel as f32) * amount.min(1.0)
        } else {
            channel as f32 * (1.0 + amount.max(-1.0))
        }
        .round()
        .clamp(0.0, 255.0) as u8
    };
    (adjust(rgb.0), adjust(rgb.1), adjust(rgb.2))
}

fn custom_accent_color(rgb: (u8, u8, u8)) -> slint::Color {
    slint::Color::from_rgb_u8(rgb.0, rgb.1, rgb.2)
}

fn custom_accent_color_alpha(rgb: (u8, u8, u8), alpha: u8) -> slint::Color {
    slint::Color::from_argb_u8(alpha, rgb.0, rgb.1, rgb.2)
}

pub fn apply_custom_accent_palette(ui: &AppWindow, hex: &str) -> Result<(), String> {
    let rgb = parse_six_digit_hex(hex)
        .ok_or_else(|| "Use HEX color in #RRGGBB format.".to_string())?;
    let (hover, bright, medium, soft) = (
        adjust_rgb(rgb, -0.14),
        adjust_rgb(rgb, 0.16),
        adjust_rgb(rgb, 0.30),
        adjust_rgb(rgb, 0.48),
    );
    ui.set_custom_accent_color(custom_accent_color(rgb));
    ui.set_custom_accent_hover(custom_accent_color(hover));
    ui.set_custom_accent_bright(custom_accent_color(bright));
    ui.set_custom_accent_medium(custom_accent_color(medium));
    ui.set_custom_accent_soft(custom_accent_color(soft));
    ui.set_custom_accent_subtle(custom_accent_color_alpha(rgb, 0x33));
    ui.set_custom_accent_faint(custom_accent_color_alpha(rgb, 0x24));
    ui.set_custom_accent_selected(custom_accent_color_alpha(rgb, 0x55));
    ui.set_custom_accent_border_muted(custom_accent_color_alpha(rgb, 0x88));
    ui.set_custom_accent_border_strong(custom_accent_color_alpha(rgb, 0xaa));
    ui.set_custom_accent_enabled(true);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{adjust_rgb, parse_six_digit_hex};

    #[test]
    fn parses_six_digit_hex_colors() {
        assert_eq!(parse_six_digit_hex("#8B5CF6"), Some((139, 92, 246)));
        assert_eq!(parse_six_digit_hex("#8b5cf6"), Some((139, 92, 246)));
    }

    #[test]
    fn rejects_invalid_hex_colors() {
        for value in ["8B5CF6", "#FFF", "#GG0000", "#12345678", ""] {
            assert_eq!(parse_six_digit_hex(value), None, "{value}");
        }
    }

    #[test]
    fn adjusts_rgb_channels_with_clamping() {
        assert_eq!(adjust_rgb((100, 150, 200), -0.5), (50, 75, 100));
        assert_eq!(adjust_rgb((100, 150, 200), 0.5), (178, 203, 228));
        assert_eq!(adjust_rgb((100, 150, 200), 2.0), (255, 255, 255));
        assert_eq!(adjust_rgb((100, 150, 200), -2.0), (0, 0, 0));
    }
}
