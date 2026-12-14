# picasso
Picture In Computed ASCII Style with Scripted Operations

## Usage

```sh
cargo run -- Face.jpg
cargo run -- Face.jpg --width 80 --height 40 --output portrait.png
cargo run -- --help
```

Picasso prints colored ASCII art in the terminal and saves a rendered image to
`ascii_output.png` by default. The default size limit is 200 columns by 200 rows.
Pass `--intermediate resized.png` to also save the resized source image.
