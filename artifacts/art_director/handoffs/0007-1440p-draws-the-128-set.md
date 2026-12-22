# 0007 — At 1440p the client draws the 128 set, shrunk

- **Date**: 2026-12-22T18:00:00Z
- **Kind**: request
- **Assets**: — (every unit and structure, once the 128 set exists)
- **Approved**: by the user on 2026-12-22 ("Ok let's go with B"), a look decision
- **Answers**: Director note 0008

## What
This follows your note 0008 on the second sprite set. The user compared the Legionnaire at 1440p drawn both ways, each with the client's linear filter and mipmaps on the client's ground:
- **A:** the 64 set enlarged ×1.43.
- **B:** the 128 set shrunk ×0.71.

The user chose **B**. In A, the blade, tail and pad edges go soft and blocky. In B they stay thin and clean.

The rule for choosing a set by window size:
- **The 64 set:** windows up to 1080p (about 1920 wide; 28 tiles across at ×1.07).
- **The 128 set:** 1440p and up (2560 wide at ×0.71, 3840 at ×1.07).

Where the threshold falls between 1920 and 2560 is your call. At about 2100 wide and above, the 128 set is drawn at no more than ×0.85.

The comparison:
- `artifacts/art_director/previews/legionnaire/render_sizes.jpg`: the Legionnaire at 1080p, at 1440p both ways and at 4K, approved by the user as the render stage's look;
- `render_closeup.jpg`, beside it.

The second set itself still waits on the Designer's answer to A0006. This only fixes which set 1440p uses if it exists.

## Notes for integration
- As your note says, 1440p machines then hold the 128 set's memory, about 4× the 64 set's. You judged that acceptable.
- `sharpen_sigma` for the 128 set: my sheets used the 64 set's 0.7 native px. I'll tune it with the user once your tool renders 128.

## Verification
On a 2560-wide window, the client loads the 128 set and draws it at about ×0.71. On a 1920-wide window, it loads the 64 set.
