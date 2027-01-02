# What this fork changes

Branch `patched` is upstream `main` plus the commits below. `main` follows upstream untouched.
The yardstick is what browsers do, not what the previous version of this crate did.

| Commit | Where | Can be dropped when |
| --- | --- | --- |
| Treat a min-content available height as max-content | `compute/mod.rs` | upstream PR 1404 is merged |
| Floor items at padding + border while resolving flexible lengths | `compute/flexbox.rs` | upstream PR 1525 is merged |
| Floor a flex container's given size at its padding and border | `compute/flexbox.rs` | upstream PR 1531 is merged |
| Floor stretched flex items at their padding and border | `compute/flexbox.rs` | upstream PR 1533 is merged |
| Freeze items whose used flex factor is zero | `compute/flexbox.rs` | upstream PR 1547 is merged |
| Block layout: floats among text, limits passed through `aspect-ratio` | `compute/block.rs`, `compute/float.rs`, `geometry.rs`, `style`, `compute/grid` | upstream places floats beside the line they are met in, and transfers limits only to `auto` axes |
| Cache: compare the whole parent size | `tree/cache.rs` | the cache key includes the parent's height |
| Leaf: measure content in the content box | `compute/leaf.rs` | `ComputeSize` subtracts padding and border |
| Flexbox: settle the width before measuring heights | `compute/flexbox.rs`, `compute/oof.rs` | `tests/hand_written/patched.rs` passes without it |
| Flexbox: limits of the height limit an item's content width | `compute/flexbox.rs` | as above |
| Flexbox: how far a scroll container goes | `compute/flexbox.rs`, `compute/common/scrollable_overflow.rs` | `scroll_containers_reach_the_margins_of_their_items` passes without it |
| Images: limits, minimum size and grid rows | `compute/flexbox.rs`, `compute/leaf.rs`, `geometry.rs` | `images_shrink_to_their_own_size` and `grid_rows_follow_images_that_fit` pass without it |
| Inline-size containment (`container-type: inline-size`) | `style`, `tree/taffy_tree.rs` | upstream has container query support |

## Rules of the flexbox commits

- The width of an item is settled, and clamped by its own limits, before its height is measured.
- Items of a wrapping container are not treated as stretched while they are measured.
- A stretched height is definite only if the container's height is.
- Percentage heights have no basis when the parent's height follows from its content. An unresolved percentage
  minimum is 0, not `auto`.
- The lines of a wrapping column are limited by its own `height` or `max-height`, also before its height is known.
- In a wrapping column, items of `auto` width that are not stretched fit the width of their line.
- An `auto` margin without room keeps the item at the start.
- Wrapping has a tolerance of 1/64 px, the unit browsers lay out in.
- The limits of an item's height limit its content width through the aspect ratio.
- An absolutely positioned box is measured for its height at the width it ends up with.

## Rules for images and other items with a ratio

- An `auto` side is limited by its own limit and by the other side's through the ratio, whichever is stricter.
- The automatic minimum of an image is its own size, or what stretching makes of it, not what a given side makes of it.
- A side that follows from a flexed one through the ratio follows it after flexing.
- The height of an image follows its width; the floor of its own height is for other content only.
- Not handled: the ratio an image has by itself applies to its content box in browsers, here to its border box.

## How far a flex container scrolls

- To the end of its items' margin boxes, and then its own padding once.
- `position: relative` does not take an item's place away, and its moved box counts as well.
- A negative margin at the end takes no more than the size of the item; an `auto` one that had to become negative takes
  nothing.
- Items without area count. A scroll container without area whose content has none either does not scroll.

## Changes to the interface

- `Style::item_is_lines`, `BlockItemStyle::is_lines` (default `false`)
- `Style::contain_inline_size` (default `false`), honoured by `TaffyTree`
- `LayoutBlockContainer::float_spot` (default `None`)
- A measure function gets content-box sizes in `known_dimensions`, never border-box sizes.

## Compared with Chrome 159

Random flexbox trees (rows, columns, wrapping, growing, shrinking, limits, percentages, margins, text, absolute
boxes), up to 29 nodes: 4 of 40,000 differ. Three are a wrapping column with negative margins and a height that follows
from its content; one is a rounding of 1/64 px. Not compared: baselines, aspect ratios, right to left.
How far scroll containers go, in the same kind of trees: 22 of 20,000 differ (177 of 4,000 before the patch). What is
left are absolutely positioned boxes on the unreachable side of a container without area.
Known: in a column whose width follows from its content, an item with an aspect ratio keeps the height of its content
where Chrome derives it from the width.

## Following upstream

1. `git fetch upstream && git push origin upstream/main:main`
2. `git rebase --onto upstream/main <old base> patched`. Drop commits upstream has made unnecessary.
3. Run the tests with the feature sets of `.github/workflows/ci.yml`, not just the default ones.
4. Compare with a browser again, and run the benches against upstream.
5. Tag the result `patched-<version>-<n>`; projects depend on a tag or a revision, never on the branch, because
   rebasing rewrites it.
