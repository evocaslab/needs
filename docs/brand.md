# Brand book: needs

Source of truth for colours, fonts and assets: [brand/brand.yaml](../brand/brand.yaml); the name lives in
`brand/brand.config.json`. Files in `brand/generated/` come from `brandforge build` and are never edited by hand (`brandforge check . --strict`).

**Tagline.** What a repo needs, written down and checked.

**Mission.** A repo states what it needs in one file, and one command checks a machine against it.

**Vision.** Nobody guesses which tools, services or variables a repo needs before it runs.

**Values** (also in `brand/book/values.en.md`, a section of `brand.yaml`):

- **Explicit.** Every need is written down.
- **Honest.** A failed check is shown as failed.
- **Plain.** Name what is missing and the command to fix it.
- **Light.** It reads and checks, and installs nothing.

## Audience

Developers and AI agents who set up a repo or a machine: they open a repo, must know what to install, and want a
yes or no with the missing item named. Not for: end users of the apps the repos build, or buyers.

## Voice

Plain, exact, short sentences. Name the tool, the context and the missing item; give the command to fix it.

| Do | Do not |
| --- | --- |
| "Missing: `uv` (develop). Install it, then run `needs check`." | "Oops, something is not set up yet!" |
| State the exit code and what it means | Hide a failed check behind a warning |
| Use the file's own words: tool, package, service, env | Invent synonyms for them |

## Mark

A rounded tile in the brand teal with a checklist inside: one ticked row and two open rows, drawn in strokes of 10
units on a 120 unit grid. The tile reads at 16 px (the favicon uses one large tick). Files: `logo-mark.svg` (full
colour), `logo-mark-mono.svg` (one colour, `currentColor`), `logo-full.svg` (lockup with the wordmark in Inter bold,
lower case), `favicon.svg`, `logo-mark-animated.svg` (the tick and rows draw in once; it rests as `logo-mark.svg` and
does not move under `prefers-reduced-motion`).

- Clear space: the height of one list row (about 20 units) on every side.
- Minimum size: mark 16 px, lockup 120 px wide.
- Do not stretch, recolour, outline, add shadows or put the mark on a busy photo; on dark use the generated dark files.

## Colour

Flat fills, no gradients. Contrast is checked for every declared pair at AA.

| Role | Light | Dark | Use |
| --- | --- | --- | --- |
| primary | `#0B6B58` | `#4FD1B0` | the tile, buttons |
| on-primary | `#FEFEFE` | `#04201A` | text and ticks on the accent |
| primary-text | `#08574A` | `#7FE3C9` | links, accent labels |
| ink | `#14151F` | `#ECEEF8` | body text |
| muted | `#545868` | `#A9AEC4` | secondary text |
| paper | `#F6F7FB` | `#111219` | page background |
| surface | `#FFFFFF` | `#1A1C26` | cards, inputs |

Type: Inter (OFL-1.1), self-hosted.

## What the brand must not suggest

- Not a package manager or installer: `needs` checks and reports; it installs nothing.
- Not magic or "AI-powered": it reads a file and compares.
- Not a task or to-do app, despite the checklist: the list belongs to the repo, not to the user.
- Not a green "all fine" stamp: a failed check is shown as failed, never in the brand colour alone.
