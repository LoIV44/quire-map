![Quire Map — page order for folded booklets](assets/banner.svg)

# Quire Map

A tiny offline Rust planner for making folded, left-bound booklets. A booklet does
not print in reading order: the first sheet pairs the last page with the first.
Quire Map draws up that sequence, pads the final signature with blank slots, and
splits a long booklet into independently folded signatures.

## Try it

With Rust 1.70 or later:

```sh
cargo run --locked --offline -- 10 2
```

This plans ten pages with at most two sheets per signature:

```text
10 pages | 2 signatures | 3 sheets | 2 blank slots

Signature 1 (outside to inside)
  Sheet   1  front [     8 | 1     ]  back [     2 | 7     ]
  Sheet   2  front [     6 | 3     ]  back [     4 | 5     ]

Signature 2 (outside to inside)
  Sheet   1  front [    -- | 9     ]  back [    10 | --    ]
```

- **PAGES:** 1–100,000, sequential page numbers starting at one.
- **MAX_SHEETS_PER_SIGNATURE:** 1–250; default 4.
- **--:** blank page position; each sheet holds four page positions.
- Front and back are shown as viewed from the respective printed side, left to
  right, with sheets ordered outside to inside.

The result is a logical order map, not a PDF editor or printer driver. For a real
printer, check the page orientation and duplex edge using an eight-page numbered
paper proof before printing the full job. No access to your documents is needed.

## Test

```sh
cargo test --locked --offline
```

The tests cover known layouts, padding, signature boundaries, invalid arguments,
and reconstructed reading order for 4,096 page-count/signature-size combinations.
No external crates or network connection required.
