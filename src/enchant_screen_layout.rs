// Horizon 26.3's EnchantmentScreen positions, in GUI pixels from its origin.
// One actual slot; the vanilla secondary (lapis) frame is intentionally masked.
pub const PANEL: [f32; 2] = [176., 166.];
pub const INPUT: [f32; 2] = [15., 47.];
pub const INVENTORY: [f32; 2] = [8., 84.];
pub const OPTIONS: [i32; 3] = [370, 371, 372];

pub fn offer(row: usize) -> [f32; 4] {
    [60., 14. + 19. * row as f32, 108., 19.]
}

pub fn row_at(pos: [f32; 2]) -> Option<usize> {
    (0..OPTIONS.len()).find(|&row| {
        let [x, y, w, h] = offer(row);
        (x..x + w).contains(&pos[0]) && (y..y + h).contains(&pos[1])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_offer_edges_are_exact_and_touch_rows_dont_overlap() {
        assert_eq!(offer(0), [60., 14., 108., 19.]);
        assert_eq!(offer(2), [60., 52., 108., 19.]);
        for (i, y) in [14., 33., 52.].into_iter().enumerate() {
            assert_eq!(row_at([60., y]), Some(i));
            assert_eq!(row_at([167.99, y + 18.99]), Some(i));
            assert_eq!(row_at([59.99, y]), None);
            assert_eq!(row_at([168., y]), None);
        }
        assert_eq!(row_at([90., 13.99]), None);
        assert_eq!(row_at([90., 71.]), None);
        assert_eq!(row_at([90., INVENTORY[1]]), None);
        assert_eq!(row_at(INPUT), None);
        assert_eq!(row_at([35., 47.]), None); // no functional lapis target
        assert_eq!(PANEL, [176., 166.]);
    }
}
