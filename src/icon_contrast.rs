//! Used at build time for embedded logos and once per extracted Windows icon.
pub(crate) fn needs_light_background(rgba: &[u8]) -> bool {
    let (mut transparent, mut visible, mut dark) = (0, 0, 0);
    for &[r, g, b, a] in rgba.as_chunks::<4>().0 {
        if a < 32 {
            transparent += 1;
        } else if a >= 128 {
            visible += 1;
            if r.max(g).max(b) <= 90 {
                dark += 1;
            }
        }
    }
    // A black silhouette disappears into the table. Preserve opaque, multicolor
    // icons and logos that already include their own contrasting background.
    visible > 0 && transparent * 5 >= visible && dark * 100 >= visible * 85
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dark_silhouettes_need_backing() {
        let clear = [0, 0, 0, 0];
        let black = [20, 20, 23, 255];
        let white = [255; 4];
        let blue = [30, 66, 227, 255];
        assert!(needs_light_background(&[black, clear].concat()));
        for pixels in [
            [black, black],
            [blue, clear],
            [white, clear],
            [clear, clear],
        ] {
            assert!(!needs_light_background(&pixels.concat()));
        }
    }
}
