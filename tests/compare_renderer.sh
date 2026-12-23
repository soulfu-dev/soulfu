#!/usr/bin/env bash
# Compares the pictures two builds of the game draw, for work on the renderer.
#
#     tests/compare_renderer.sh <reference> [<binary>] [<output dir>]
#
# <reference> is a game binary or a git commit; a commit is built once into
# build/renderer-ref/<commit> (release, game only) and kept there. <binary>
# defaults to build/release/soulfu. Every scene in tests/visual/*.txt is
# played with both, with a fixed seed and SOULFU_FIXED_STEP so that the runs
# draw the same frames, and each pair of screenshots is compared. The output
# directory (default build/renderer-compare) gets both pictures and a diff
# picture per shot. Needs Python with Pillow.
#
# Exit code: 0 if every shot matches within the tolerance (SOULFU_DIFF_LIMIT,
# the percentage of pixels allowed to differ by more than 16 in some channel,
# default 0.5), 1 otherwise.
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
ref="${1:?usage: $0 <reference binary or commit> [<binary>] [<output dir>]}"
new="${2:-$root/build/release/soulfu}"
out="${3:-$root/build/renderer-compare}"
limit="${SOULFU_DIFF_LIMIT:-0.5}"
datafile="${SOULFU_DATAFILE:-$root/build/release/datafile.sdf}"

if [ ! -x "$ref" ]; then
    commit="$(git -C "$root" rev-parse --short "$ref")" || exit 2
    dir="$root/build/renderer-ref/$commit"
    if [ ! -x "$dir/build/soulfu" ]; then
        echo "Building the reference renderer from $commit..."
        rm -rf "$dir" && mkdir -p "$dir/src"
        git -C "$root" archive "$commit" | tar -x -C "$dir/src" || exit 2
        cmake -S "$dir/src" -B "$dir/build" -G Ninja -DCMAKE_BUILD_TYPE=Release >"$dir/configure.log" 2>&1 &&
            cmake --build "$dir/build" --target soulfu >"$dir/build.log" 2>&1 ||
            { echo "Building $commit failed, see $dir"; exit 2; }
    fi
    ref="$dir/build/soulfu"
fi

rm -rf "$out" && mkdir -p "$out"
status=0
for scene in "$root"/tests/visual/*.txt; do
    name="$(basename "$scene" .txt)"
    script="$out/$name.txt"
    { echo "#env SOULFU_SEED=12345"; echo "#env SOULFU_FIXED_STEP=1"; cat "$scene"; } > "$script"
    for side in ref new; do
        binary="$ref"; [ $side = new ] && binary="$new"
        SOULFU_BINARY="$binary" SOULFU_DATAFILE="$datafile" \
            "$root/tests/run_game.sh" "$script" "$out/$name-$side" >/dev/null 2>&1 &
    done
    wait
done

python3 - "$out" "$limit" <<'PY' || status=1
import os, sys
from PIL import Image, ImageChops
out, limit = sys.argv[1], float(sys.argv[2])
failed = False
for run in sorted(d[:-4] for d in os.listdir(out) if d.endswith("-ref")):
    for shot in sorted(f for f in os.listdir(os.path.join(out, run + "-ref")) if f.endswith(".png")):
        a = Image.open(os.path.join(out, run + "-ref", shot)).convert("RGB")
        path = os.path.join(out, run + "-new", shot)
        if not os.path.exists(path):
            print("%-28s MISSING in the new build" % (run + "/" + shot)); failed = True; continue
        b = Image.open(path).convert("RGB")
        diff = ImageChops.difference(a, b)
        mask = diff.convert("L").point(lambda v: 255 if v > 16 else 0)
        percent = 100.0 * mask.histogram()[255] / (a.width * a.height)
        # The diff picture: the reference, darkened, with differing pixels in red
        picture = Image.composite(Image.new("RGB", a.size, (255, 0, 0)), a.point(lambda v: v // 3), mask)
        picture.save(os.path.join(out, "%s-%s-diff.png" % (run, shot[:-4])))
        bad = percent > limit
        failed |= bad
        print("%-28s %6.2f%% differ%s" % (run + "/" + shot, percent, "  <-- over %.2f%%" % limit if bad else ""))
sys.exit(1 if failed else 0)
PY
[ $status -eq 0 ] && echo "All shots match." || echo "Some shots differ; see $out"
exit $status
