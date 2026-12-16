# Credits and Sources

Every third-party source used for the game's art, with its licence or terms. Nothing third-party ships in the game unless it is listed here with a licence the user has approved.

## Shipped in the game

*None yet.* All models so far are built by our own Blender scripts (`art/studies/`).

## Tools and services (nothing from them ships)

### Google Gemini API image models ("Nano Banana")
- **Use**: concept art and paint-overs of our own block-out renders. **Reference only**: concept images never ship in the game; the game's sprites come from our own 3D models. Agreed with the user 2026-12-15.
- **Client**: `art/tools/nano_banana.py` (the key lives outside the repo, in `~/.config/space_crystals/google_image_api.env`).
- **Terms**: Gemini API Additional Terms of Service, effective March 23, 2026, read 2026-12-15 at https://aistudio.google.com/docs/terms (redirected from ai.google.dev/gemini-api/terms), plus the Generative AI Prohibited Use Policy.
  - Google won't claim ownership of generated content; it may generate the same or similar content for others (no exclusivity). We are responsible for how we use it.
  - **Paid service** only through a Cloud project with an active billing account (the user's key is set up that way). Then Google doesn't use prompts, uploaded images or responses to improve its products; it logs them for a limited period to detect policy violations. Unpaid (free-tier) use lets Google use inputs and outputs and have humans review them.
  - Users must be 18 or older; for professional or business use, not consumer use; no use to build competing models; no bypassing safety filters; no content that violates others' rights (including intellectual property).
- **Practice**: no real people, trademarks or other games' characters as references or in prompts. Generated images stay out of git unless the user approves one as a concept reference.
- **Concept references in git** (the user's picks; reference only, never shipped):
  - `artifacts/art_director/previews/{peacekeeper,rocketman,field_engineer,drone_operator}/concept.jpg` and `concept_64px.png`: the GDO infantry paintings the user chose on 2026-12-16 (the Peacekeeper's gun edit and the Drone Operator's edit as a woman, both the user's picks, by `gemini-3-pro-image`); `previews/agent/look_reference.jpg`: the Syndicate look reference the user called "quite good" on 2026-12-16 (study 0005 Syndicate round 3, `gemini-3-pro-image`) (study 0005; Peacekeeper and Drone Operator by `gemini-3.1-flash-image`, Rocketman and Field Engineer by `gemini-3-pro-image`), painted over our own block-outs.
  - `artifacts/art_director/previews/{agent,grenadier,guard}/concept.jpg` and `concept_64px.png`: the Syndicate infantry paintings the user chose on 2026-12-16 (study 0005 round 5, painted over our own block-outs, then edited): Agent S5-N-AG2 (`gemini-3.1-flash-image`; its harness by a `gemini-3-pro-image` edit), Grenadier S5-P-GR9 (`gemini-3-pro-image`; the launcher and the harness by its edits), Guard S5-N-GU4 (`gemini-3.1-flash-image`; the laser by a `gemini-3-pro-image` edit). Each green eye light is our own paint-over (`art/studies/0005_infantry/eye_light.py`).
  - `artifacts/art_director/previews/recruit/concept.jpg` and `concept_64px.png`: the Cults Recruit the user chose on 2026-12-16 (study 0005 Cults round 2): C2-N-RE5, a `gemini-3.1-flash-image` painting over our own block-out, then three `gemini-3-pro-image` edits (the shovel and sack removed, the hands wrapped, the patch in player colour; the rope belt made a sash; the head wrap and scarf in C2-P-RE1's style). `concept_metabolism.jpg` and `concept_metabolism_64px.png`: its Improved Metabolism look, C3-P-RM (`gemini-3-pro-image` over our own block-out, with C2-N-RE2 as the look reference), chosen the same day; `concept_constitution.jpg` and `concept_constitution_64px.png`: its Enhanced Constitution look, C3-P-RC (the same, with C2-N-RE4 as the look reference), chosen the same day; `concept_both.jpg` and `concept_both_64px.png`: its look with both augmentations, C3-P-RB2 (a `gemini-3-pro-image` edit of C3-P-RM), chosen the same day.
  - `artifacts/art_director/previews/militant/concept.jpg` and `concept_64px.png`: the Cults Militant the user chose on 2026-12-16 (study 0005 Cults round 4): C4-N-MI, a `gemini-3.1-flash-image` painting over our own block-out, with C2-N-RE5 as the look reference.
  - `artifacts/art_director/previews/gunner/concept.jpg` and `concept_64px.png`: the Cults Gunner the user chose on 2026-12-16 (study 0005 Cults round 4): C4-N-GS, the same way.
