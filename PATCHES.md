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

## Changes to the interface

- `Style::item_is_lines`, `BlockItemStyle::is_lines` (default `false`)
- `Style::contain_inline_size` (default `false`), honoured by `TaffyTree`
- `LayoutBlockContainer::float_spot` (default `None`)
- A measure function gets content-box sizes in `known_dimensions`, never border-box sizes.

## Compared with Chrome 159

Random flexbox trees (rows, columns, wrapping, growing, shrinking, limits, percentages, margins, text, absolute
boxes), up to 29 nodes: 4 of 40,000 differ. Three are a wrapping column with negative margins and a height that follows
from its content; one is a rounding of 1/64 px. Not compared: baselines, aspect ratios, right to left.
Known: in a column whose width follows from its content, an item with an aspect ratio keeps the height of its content
where Chrome derives it from the width.

## Following upstream

1. `git fetch upstream && git push origin upstream/main:main`
2. `git rebase --onto upstream/main <old base> patched`. Drop commits upstream has made unnecessary.
3. Run the tests with the feature sets of `.github/workflows/ci.yml`, not just the default ones.
4. Compare with a browser again, and run the benches against upstream.
5. Tag the result `patched-<version>-<n>`; projects depend on a tag or a revision, never on the branch, because
   rebasing rewrites it.
