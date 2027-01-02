//! What this fork changes, see `PATCHES.md`. Every expected number is what Chrome 159 gives.
#[cfg(all(test, feature = "flexbox"))]
mod patched {
    use taffy::prelude::*;

    /// Words of these widths, 20px high, that wrap. A text that wraps takes all the width it is given.
    type Words = &'static [f32];

    fn measure(known: Size<Option<f32>>, space: Size<AvailableSpace>, words: Option<&mut Words>) -> Size<f32> {
        let Some(words) = words else { return known.unwrap_or(Size::ZERO) };
        let limit = known.width.unwrap_or(match space.width {
            AvailableSpace::Definite(width) => width,
            AvailableSpace::MinContent => 0.0,
            AvailableSpace::MaxContent => f32::INFINITY,
        });
        let (mut x, mut lines) = (0.0, 1);
        for word in words.iter() {
            if x > 0.0 && x + word > limit {
                (x, lines) = (0.0, lines + 1);
            }
            x += word;
        }
        let widest = words.iter().copied().fold(0.0, f32::max);
        let width = limit.min(words.iter().sum()).max(widest);
        Size { width: known.width.unwrap_or(width), height: known.height.unwrap_or(lines as f32 * 20.0) }
    }

    fn layout(tree: &mut TaffyTree<Words>, root: NodeId) {
        tree.compute_layout_with_measure(root, Size::MAX_CONTENT, |inputs, _, words, style| {
            taffy::compute_leaf_layout(inputs, style, |_, _| 0.0, |known, space| measure(known, space, words))
        })
        .unwrap();
    }
    fn rect(tree: &TaffyTree<Words>, node: NodeId) -> [f32; 4] {
        let l = tree.layout(node).unwrap();
        [l.location.x, l.location.y, l.size.width, l.size.height]
    }
    fn column() -> Style {
        Style { display: Display::Flex, flex_direction: FlexDirection::Column, ..Default::default() }
    }
    fn row() -> Style {
        Style { display: Display::Flex, ..Default::default() }
    }
    fn wide(width: f32) -> Size<Dimension> {
        Size { width: length(width), height: auto() }
    }
    fn high(height: f32) -> Size<Dimension> {
        Size { width: auto(), height: length(height) }
    }

    /// A size measured under one parent height was given back under another.
    #[test]
    fn percentage_height_follows_the_parent() {
        let mut tree = TaffyTree::<Words>::new();
        let content = tree.new_leaf(Style { size: high(150.0), flex_shrink: 0.0, ..Default::default() }).unwrap();
        let style = Style {
            position: Position::Absolute,
            size: Size { width: length(80.0), height: Dimension::max_content() },
            max_size: Size { width: auto(), height: percent(0.5) },
            ..column()
        };
        let inner = tree.new_with_children(style, &[content]).unwrap();
        let outer = |height| Style { size: Size { width: length(300.0), height: length(height) }, ..row() };
        let root = tree.new_with_children(outer(100.0), &[inner]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, inner)[3], 50.0);
        tree.set_style(root, outer(200.0)).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, inner)[3], 100.0);
    }

    /// Text in a box with a padding wrapped as if it had the padding's width too.
    #[test]
    fn text_wraps_inside_the_padding() {
        let mut tree = TaffyTree::<Words>::new();
        let padding = Rect { left: length(20.0), right: length(20.0), top: zero(), bottom: zero() };
        let text = tree
            .new_leaf_with_context(Style { size: wide(100.0), padding, ..Default::default() }, &[30.0, 30.0, 30.0])
            .unwrap();
        let root = tree.new_with_children(Style { size: wide(300.0), ..column() }, &[text]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, text), [0.0, 0.0, 100.0, 40.0]);
    }

    /// A row in a column that does not stretch it was as wide as its text on one line, out of the column.
    #[test]
    fn a_row_shrinks_to_the_space_there_is() {
        let mut tree = TaffyTree::<Words>::new();
        let text = tree.new_leaf_with_context(Style::default(), &[40.0, 40.0, 40.0, 40.0]).unwrap();
        let inner = tree.new_with_children(row(), &[text]).unwrap();
        let root = tree
            .new_with_children(Style { size: wide(100.0), align_items: AlignItems::CENTER, ..column() }, &[inner])
            .unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, inner), [0.0, 0.0, 100.0, 40.0]);
        assert_eq!(rect(&tree, root)[3], 40.0);
    }

    /// The items' own widths count when the width is found, whatever their flex basis.
    #[test]
    fn width_of_growing_items() {
        let mut tree = TaffyTree::<Words>::new();
        let item = Style { flex_grow: 1.0, flex_basis: length(0.0), ..Default::default() };
        let items = [(); 2].map(|_| tree.new_leaf_with_context(item.clone(), &[40.0, 40.0]).unwrap());
        let inner = tree.new_with_children(row(), &items).unwrap();
        let root = tree
            .new_with_children(Style { size: wide(300.0), align_items: AlignItems::FLEX_START, ..column() }, &[inner])
            .unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, inner), [0.0, 0.0, 160.0, 20.0]);
    }

    /// A box counted with its own `min-width` as its flex base size.
    #[test]
    fn min_size_is_not_the_flex_base_size() {
        let mut tree = TaffyTree::<Words>::new();
        let empty = tree.new_leaf(Style::default()).unwrap();
        let min = Style { min_size: Size { width: length(100.0), height: auto() }, flex_grow: 1.0, ..row() };
        let first = tree.new_with_children(min, &[empty]).unwrap();
        let second = tree.new_leaf(Style { flex_grow: 1.0, ..Default::default() }).unwrap();
        let root =
            tree.new_with_children(Style { size: Size::from_lengths(300.0, 10.0), ..row() }, &[first, second]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, first)[2], 150.0);
        assert_eq!(rect(&tree, second)[2], 150.0);
    }

    /// A column that wraps is as wide as its lines side by side, and wraps the same way when it is placed.
    #[test]
    fn column_that_wraps() {
        let mut tree = TaffyTree::<Words>::new();
        let items = [30.0, 50.0, 70.0]
            .map(|w| tree.new_leaf(Style { size: Size::from_lengths(w, 60.0), ..Default::default() }).unwrap());
        let style = Style {
            flex_wrap: FlexWrap::Wrap,
            max_size: Size { width: auto(), height: length(130.0) },
            gap: Size { width: length(9.0), height: zero() },
            ..column()
        };
        let inner = tree.new_with_children(style, &items).unwrap();
        let root = tree
            .new_with_children(Style { size: wide(1000.0), align_items: AlignItems::FLEX_START, ..row() }, &[inner])
            .unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, inner), [0.0, 0.0, 129.0, 120.0]);
        assert_eq!(items.map(|item| rect(&tree, item)[0]), [0.0, 0.0, 59.0]);
    }

    /// An item that is too wide for its line keeps to its start.
    #[test]
    fn auto_margin_without_room() {
        let mut tree = TaffyTree::<Words>::new();
        let margin = Rect { left: auto(), right: zero(), top: zero(), bottom: zero() };
        let item = tree.new_leaf(Style { size: wide(136.0), margin, ..Default::default() }).unwrap();
        let root = tree.new_with_children(Style { size: wide(56.0), ..column() }, &[item]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, item)[0], 0.0);
    }

    /// A percentage of a height that is not known is no minimum at all, not the automatic one.
    #[test]
    fn unresolved_percentage_minimum() {
        let mut tree = TaffyTree::<Words>::new();
        let content = tree.new_leaf(Style { size: high(110.0), ..Default::default() }).unwrap();
        let min_size = Size { width: auto(), height: percent(1.0) };
        let item = tree.new_with_children(Style { min_size, flex_basis: length(13.0), ..row() }, &[content]).unwrap();
        let inner = tree.new_with_children(column(), &[item]).unwrap();
        let root = tree.new_with_children(Style { size: wide(390.0), ..column() }, &[inner]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, item), [0.0, 0.0, 390.0, 13.0]);
    }

    /// Nor is a height known that follows from the content of the parent.
    #[test]
    fn percentage_of_a_content_height() {
        let mut tree = TaffyTree::<Words>::new();
        let text = tree.new_leaf_with_context(Style::default(), &[40.0]).unwrap();
        let min_size = Size { width: auto(), height: percent(1.0) };
        let content = tree.new_leaf(Style::default()).unwrap();
        let item = tree.new_with_children(Style { min_size, ..row() }, &[content]).unwrap();
        let middle = tree.new_with_children(Style { align_items: AlignItems::CENTER, ..row() }, &[text, item]).unwrap();
        let outer = tree.new_with_children(Style { align_items: AlignItems::FLEX_START, ..row() }, &[middle]).unwrap();
        let root = tree.new_with_children(Style { size: wide(390.0), ..column() }, &[outer]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, middle), [0.0, 0.0, 40.0, 20.0]);
        assert_eq!(rect(&tree, item), [40.0, 10.0, 0.0, 0.0]);
    }

    /// The items of a column that wraps can be wider than it. Their height is that at their own width.
    #[test]
    fn item_wider_than_a_column_that_wraps() {
        let mut tree = TaffyTree::<Words>::new();
        let padding = |top, bottom| Rect { left: zero(), right: zero(), top: length(top), bottom: length(bottom) };
        let first = tree.new_leaf(Style { padding: padding(11.0, 0.0), ..Default::default() }).unwrap();
        let second =
            tree.new_leaf(Style { size: wide(192.0), padding: padding(0.0, 14.0), ..Default::default() }).unwrap();
        let item = tree.new_with_children(Style { flex_wrap: FlexWrap::Wrap, ..row() }, &[first, second]).unwrap();
        let wrapping = Style { flex_wrap: FlexWrap::Wrap, size: wide(94.0), ..column() };
        let inner = tree.new_with_children(wrapping, &[item]).unwrap();
        let root = tree.new_with_children(Style { size: Size::from_lengths(390.0, 844.0), ..row() }, &[inner]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, item), [0.0, 0.0, 192.0, 14.0]);
    }

    /// A box is as high as it needs to be at the width its `max-width` leaves it.
    #[test]
    fn height_at_the_limited_width() {
        let mut tree = TaffyTree::<Words>::new();
        let padding = |top| Rect { left: zero(), right: zero(), top: length(top), bottom: zero() };
        let first = tree.new_leaf(Style { size: wide(69.0), padding: padding(12.0), ..Default::default() }).unwrap();
        let second = tree.new_leaf(Style { padding: padding(19.0), ..Default::default() }).unwrap();
        let style = Style {
            position: Position::Absolute,
            flex_wrap: FlexWrap::Wrap,
            max_size: Size { width: length(66.0), height: auto() },
            ..row()
        };
        let item = tree.new_with_children(style, &[first, second]).unwrap();
        let root = tree.new_with_children(Style { size: Size::from_lengths(390.0, 844.0), ..row() }, &[item]).unwrap();
        layout(&mut tree, root);
        assert_eq!(rect(&tree, item), [0.0, 0.0, 66.0, 31.0]);
    }

    /// The limits of an item's height limit its width too, and so the width its container fits to.
    #[test]
    fn a_container_fits_a_width_that_follows_from_limits_of_the_height() {
        let cases: [(Style, Option<f32>, Option<f32>, Words, f32); 4] = [
            (column(), Some(90.0), None, &[], 100.0),
            (column(), None, Some(40.0), &[60.0], 50.0),
            (row(), Some(90.0), None, &[], 100.0),
            (row(), None, Some(40.0), &[60.0], 50.0),
        ];
        for (container, min, max, words, expected) in cases {
            let mut tree = TaffyTree::<Words>::new();
            let limit = |height: Option<f32>| Size { width: auto(), height: height.map_or(auto(), length) };
            let style = Style {
                min_size: limit(min),
                max_size: limit(max),
                aspect_ratio: Some(1.0),
                box_sizing: BoxSizing::ContentBox,
                padding: Rect::length(5.0),
                ..Default::default()
            };
            let item = tree.new_leaf_with_context(style, words).unwrap();
            let container = tree.new_with_children(container, &[item]).unwrap();
            layout(&mut tree, container);
            assert_eq!((rect(&tree, container)[2], rect(&tree, item)[2]), (expected, expected));
        }
    }

    /// `container-type: inline-size`: the width comes from outside, the height from the content.
    #[test]
    fn inline_size_containment_ignores_the_width_of_children() {
        let cases: [(Style, Style, [f32; 4]); 5] = [
            // not stretched: only its own padding
            (Style { align_items: AlignItems::FLEX_START, ..column() }, Style::default(), [0.0, 0.0, 10.0, 30.0]),
            (column(), Style::default(), [0.0, 0.0, 390.0, 30.0]),
            (row(), Style { flex_grow: 1.0, ..Default::default() }, [0.0, 0.0, 390.0, 844.0]),
            (
                row(),
                Style { min_size: Size { width: length(50.0), height: auto() }, ..Default::default() },
                [0.0, 0.0, 50.0, 844.0],
            ),
            (
                row(),
                Style { size: Size { width: length(80.0), height: auto() }, ..Default::default() },
                [0.0, 0.0, 80.0, 844.0],
            ),
        ];
        for (root, item, expected) in cases {
            let mut tree = TaffyTree::<Words>::new();
            let child = tree.new_leaf(Style { size: Size::from_lengths(200.0, 20.0), ..Default::default() }).unwrap();
            let item = tree
                .new_with_children(Style { contain_inline_size: true, padding: Rect::length(5.0), ..item }, &[child])
                .unwrap();
            let root =
                tree.new_with_children(Style { size: Size::from_lengths(390.0, 844.0), ..root }, &[item]).unwrap();
            layout(&mut tree, root);
            assert_eq!(rect(&tree, item), expected);
        }
    }

    /// How far a scroll container goes: to the end of the margin boxes and its own padding, as they are without
    /// `position: relative`, whether or not they have area.
    #[cfg(feature = "content_size")]
    #[test]
    fn scroll_containers_reach_the_margins_of_their_items() {
        let tall =
            |width: f32| Style { size: Size::from_lengths(width, 150.0), flex_shrink: 0.0, ..Default::default() };
        let below =
            |bottom: LengthPercentageAuto, item: Style| Style { margin: Rect { bottom, ..Rect::zero() }, ..item };
        let moved = Style {
            position: Position::Relative,
            inset: Rect { top: length(-30.0), ..Rect::auto() },
            ..below(length(20.0), tall(50.0))
        };
        let cases: [(Style, f32); 6] = [
            (tall(50.0), 70.0),
            (below(length(20.0), tall(50.0)), 90.0),
            (below(length(-20.0), tall(50.0)), 60.0),
            (below(auto(), tall(50.0)), 70.0),
            (moved, 90.0),
            (tall(0.0), 70.0),
        ];
        for (item, expected) in cases {
            let mut tree = TaffyTree::<Words>::new();
            let item = tree.new_leaf(item).unwrap();
            let container = Style {
                overflow: taffy::Point { x: taffy::Overflow::Hidden, y: taffy::Overflow::Hidden },
                size: Size::from_lengths(100.0, 100.0),
                padding: Rect::length(10.0),
                ..column()
            };
            let container = tree.new_with_children(container, &[item]).unwrap();
            layout(&mut tree, container);
            assert_eq!(tree.layout(container).unwrap().scroll_height(), expected);
        }
    }

    /// Images of these sizes, never wider than what they are in, and how large they get.
    fn images(container: Style, items: &[([f32; 2], Style)]) -> Vec<[f32; 2]> {
        let mut tree = TaffyTree::<[f32; 2]>::new();
        let items: Vec<NodeId> = items
            .iter()
            .map(|(natural, style)| {
                let style = Style {
                    item_is_replaced: true,
                    aspect_ratio: style.aspect_ratio.or(Some(natural[0] / natural[1])),
                    max_size: Size { width: percent(1.0), ..style.max_size },
                    ..style.clone()
                };
                tree.new_leaf_with_context(style, *natural).unwrap()
            })
            .collect();
        let container = tree.new_with_children(container, &items).unwrap();
        tree.compute_layout_with_measure(container, Size::MAX_CONTENT, |inputs, _, natural, style| {
            taffy::compute_leaf_layout(
                inputs,
                style,
                |_, _| 0.0,
                |known, _| {
                    let [width, height] = natural.map_or([0.0; 2], |natural| *natural);
                    let ratio = width / height;
                    match (known.width, known.height) {
                        (Some(width), None) => Size { width, height: width / ratio },
                        (None, Some(height)) => Size { width: height * ratio, height },
                        known => Size { width: known.0.unwrap_or(width), height: known.1.unwrap_or(height) },
                    }
                },
            )
        })
        .unwrap();
        items.iter().map(|&item| tree.layout(item).unwrap().size).map(|size| [size.width, size.height]).collect()
    }

    /// An image shrinks to its own size rather than to its given one, and both its limits apply to both its sides.
    #[test]
    fn images_shrink_to_their_own_size() {
        let limited = Style {
            max_size: Size { width: auto(), height: LengthPercentageAuto::length(64.0) },
            ..Default::default()
        };
        let items = [
            ([60.0, 40.0], Style::default()),
            ([60.0, 40.0], Style { size: wide(80.0), ..Default::default() }),
            ([60.0, 40.0], Style { size: high(80.0), ..Default::default() }),
            ([600.0, 300.0], limited),
        ];
        let container = Style {
            size: wide(390.0),
            gap: Size { width: length(8.0), height: zero() },
            align_items: AlignItems::CENTER,
            ..row()
        };
        assert_eq!(images(container, &items), [[60.0, 40.0], [60.0, 40.0], [120.0, 80.0], [128.0, 64.0]]);
    }

    /// A row of a grid is as high as the images in it are once they fit their columns.
    #[test]
    #[cfg(feature = "grid")]
    fn grid_rows_follow_images_that_fit() {
        let items = [
            ([300.0, 200.0], Style::default()),
            ([300.0, 200.0], Style { size: Size::from_percent(1.0, 1.0), ..Default::default() }),
            (
                [300.0, 200.0],
                Style {
                    size: Size { width: percent(1.0), height: auto() },
                    aspect_ratio: Some(1.0),
                    ..Default::default()
                },
            ),
        ];
        let container = Style {
            display: Display::Grid,
            size: wide(360.0),
            grid_template_columns: vec![minmax(length(0.0), fr(1.0)); 3],
            ..Default::default()
        };
        assert_eq!(images(container, &items), [[120.0, 80.0], [120.0, 120.0], [120.0, 120.0]]);
    }
}
