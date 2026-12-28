"""Dominant colours, brightness, key, shadows and warmth of an image.

Colours are clustered in CIELAB space, where distances roughly match how
different two colours look. The image is first reduced to about 65,000
pixels, which is plenty for a stable palette and keeps analysis fast.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image, ImageOps

SAMPLE_WIDTH = 340
CLUSTERS = 6
KEEP = 5
SEED = 7  # fixed, so the same image always gives the same palette

# sRGB D65 to XYZ
_RGB_TO_XYZ = np.array(
    [
        [0.4124564, 0.3575761, 0.1804375],
        [0.2126729, 0.7151522, 0.0721750],
        [0.0193339, 0.1191920, 0.9503041],
    ]
)
_XYZ_TO_RGB = np.linalg.inv(_RGB_TO_XYZ)
_WHITE = np.array([0.95047, 1.0, 1.08883])


def _srgb_to_linear(c: np.ndarray) -> np.ndarray:
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def _linear_to_srgb(c: np.ndarray) -> np.ndarray:
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def rgb_to_lab(rgb: np.ndarray) -> np.ndarray:
    """Convert an (N, 3) array of sRGB values in 0..1 to CIELAB."""
    xyz = _srgb_to_linear(rgb) @ _RGB_TO_XYZ.T / _WHITE
    f = np.where(xyz > (6 / 29) ** 3, np.cbrt(xyz), xyz / (3 * (6 / 29) ** 2) + 4 / 29)
    return np.stack([116 * f[:, 1] - 16, 500 * (f[:, 0] - f[:, 1]), 200 * (f[:, 1] - f[:, 2])], axis=1)


def lab_to_rgb(lab: np.ndarray) -> np.ndarray:
    fy = (lab[:, 0] + 16) / 116
    f = np.stack([fy + lab[:, 1] / 500, fy, fy - lab[:, 2] / 200], axis=1)
    xyz = np.where(f > 6 / 29, f**3, 3 * (6 / 29) ** 2 * (f - 4 / 29)) * _WHITE
    return _linear_to_srgb(xyz @ _XYZ_TO_RGB.T)


def _kmeans(points: np.ndarray, k: int, rng: np.random.Generator, rounds: int = 25):
    # k-means++ initialisation
    centers = [points[rng.integers(len(points))]]
    for _ in range(1, k):
        dist = np.min(((points[:, None, :] - np.array(centers)[None]) ** 2).sum(-1), axis=1)
        centers.append(points[rng.choice(len(points), p=dist / dist.sum())])
    centers = np.array(centers)
    for _ in range(rounds):
        labels = np.argmin(((points[:, None, :] - centers[None]) ** 2).sum(-1), axis=1)
        moved = np.array([points[labels == i].mean(0) if np.any(labels == i) else centers[i] for i in range(k)])
        if np.allclose(moved, centers, atol=0.05):
            break
        centers = moved
    return centers, labels


def tone(lab: np.ndarray) -> dict:
    """How light or dark a picture feels, beyond its average lightness.

    ``key`` is the perceived lightness of its middle tones and brightest passages, with saturated
    colour counted as lighter, as the eye sees it: low for a nocturne or a candlelit scene, not for a
    vivid picture that merely has deep shadows. ``shadows`` is how light its darkest tenth is: high
    for an airy picture without heavy shadows.
    """
    perceived = lab[:, 0] + 0.4 * np.hypot(lab[:, 1], lab[:, 2])
    key = (0.5 * np.percentile(perceived, 90) + 0.5 * np.percentile(perceived, 50)) / 100
    return {
        "key": round(float(np.clip(key, 0, 1)), 3),
        "shadows": round(float(np.percentile(lab[:, 0], 10) / 100), 3),
    }


def analyze(path: Path) -> dict:
    """Return the `colors` block for an image file."""
    with Image.open(path) as image:
        image = ImageOps.exif_transpose(image).convert("RGB")
        height = round(image.height * SAMPLE_WIDTH / image.width)
        small = image.resize((SAMPLE_WIDTH, height), Image.Resampling.BOX)
    rgb = np.asarray(small, dtype=np.float64).reshape(-1, 3) / 255
    lab = rgb_to_lab(rgb)

    centers, labels = _kmeans(lab, CLUSTERS, np.random.default_rng(SEED))
    shares = np.bincount(labels, minlength=CLUSTERS) / len(labels)
    order = np.argsort(-shares)[:KEEP]
    hexes = ["#" + "".join(f"{round(v * 255):02x}" for v in lab_to_rgb(centers[i : i + 1])[0]) for i in order]
    return {
        "dominant": [{"hex": hexes[n], "share": round(float(shares[i]), 3)} for n, i in enumerate(order)],
        "brightness": round(float(lab[:, 0].mean() / 100), 3),
        **tone(lab),
        # b* is the yellow-blue axis, the main signal for warm versus cool.
        "warmth": round(float(np.tanh(lab[:, 2].mean() / 25)), 3),
    }
