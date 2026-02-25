# etch
![GitHub License](https://img.shields.io/github/license/100121108/etch)

Burn invisible watermarks into images using DCT-domain embedding. Survives JPEG compression.

## Install

```sh
cargo install --git https://github.com/8124562/etch
```

## Usage

```sh
# embed a watermark
etch encode -i photo.png -o watermarked.png -m "Copyright 2025"

# extract it
etch decode -i watermarked.png

# with a secret key
etch encode -i photo.png -o watermarked.png -m "secret" -k my-key
etch decode -i watermarked.png -k my-key
```

## Options

### `encode`

| Flag | Default | Description |
|------|---------|-------------|
| `-i, --input` | | Input image path |
| `-o, --output` | | Output image path |
| `-m, --message` | | Message to embed |
| `-k, --key` | `etch` | Secret key for watermark placement |
| `-s, --strength` | `25.0` | Embedding strength (higher = more robust but more visible) |
| `-r, --redundancy` | `3` | Each bit is embedded this many times (majority vote on decode) |

### `decode`

| Flag | Default | Description |
|------|---------|-------------|
| `-i, --input` | | Watermarked image path |
| `-k, --key` | `etch` | Secret key used during encoding |
| `-s, --strength` | `25.0` | Strength used during encoding |
| `-r, --redundancy` | `3` | Redundancy used during encoding |

## How it works

The image is split into 8x8 blocks and transformed into the frequency domain via [DCT-II](https://en.wikipedia.org/wiki/Discrete_cosine_transform#DCT-II) — the same transform JPEG uses internally. Bits are embedded into mid-frequency coefficients using [Quantization Index Modulation](https://en.wikipedia.org/wiki/Quantization_index_modulation), which naturally survives JPEG recompression because JPEG applies similar quantization. A secret key shuffles block order so only the keyholder can extract the message.

## References

- [DCT-II — Wikipedia](https://en.wikipedia.org/wiki/Discrete_cosine_transform#DCT-II)
- [JPEG compression — how DCT is used](https://en.wikipedia.org/wiki/JPEG#Discrete_cosine_transform)
- [QIM watermarking — Chen & Wornell, 2001](https://ieeexplore.ieee.org/document/959287)
