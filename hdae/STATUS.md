# Project status

The project owner rejected the Gate 6.2 AI implementation on 2026-12-14 and
directed a complete restart of its technical architecture, user interface, and
user experience. The rejected Assistant runtime, provider, credential, memory,
schedule, conversation, tool, Editor-integration, and panel implementation has
been reverted. Only independently useful desktop input, Workspace isolation,
and QEMU verification fixes discovered during that branch are retained. No
prior Gate 6.2 implementation or interaction design is an accepted starting
point. Gate 6.2 is intentionally deferred. If it is reactivated, discovery must
first compare a full Outpost-owned AI harness, an MCP-based architecture, and a
justified hybrid before a replacement gate is defined or coded. The current
next product gate is Gate 7 System Care experience alignment after the retained
non-AI hardening is merged.

## Outcome and invariants

Create Outpost as a beautiful, lightweight, fast, clean, and simple Rocky Linux
Wayland desktop. Each Workspace has exactly one authoritative scene and live
framebuffer; Work and Overview sample it; rendering and input share geometry;
Overview is always live while visible; every Workspace contains all of its
applications and descendant processes in one isolation container; rendering is
damage-driven; Rust, Smithay, and GTK 4 are confirmed; upstream dependencies
remain pristine and unpatched.

## Current gate

Gates 1 through 6 were accepted by the project owner and moved to
`gates-done/`. Gate 5 pull request #4 was merged into `main` as `868f75f` on
2026-12-10 after the dynamic Overview ratio correction and one-empty-Workspace
startup refinement. Gate 6's high-impact Workspace isolation and
policy-transparent SELinux foundation was accepted at the project-owner Rocky
QEMU checkpoint on 2026-12-12; its dedicated branch is being delivered through
the authorized pull request, <https://github.com/gmkurtzer/outpost/pull/6>.
Application portals/devices, agent authority,
central managed policy, privileged resource controls, SELinux login/session
transitions, and a fourth guarded filesystem profile remain deferred as Gates
6.1 through 6.6. Gate 7 is now the earliest open gate and has not yet been
aligned or authorized for implementation.

At the project owner's request, the approved Gate 5.1 native editor is now
integrated on this current branch for Rocky QEMU review. The Gate 6 Workspace
supervisor launches `outpost-editor`, and the QEMU build installs both its
binary and desktop entry. `make editor-check`, the foundation check, the QEMU
harness contract, seven portable Workspace tests, formatting, and a Linux
`outpost-workspace-supervisor` compile check pass. The exact next editor action
is project-owner launch and interaction review in Rocky QEMU; no QEMU process
was started or stopped during reconciliation.

The editor review feedback is implemented locally: the custom toolbar is gone,
one right-aligned native title-bar menu owns document actions and configuration,
and the tab strip appears only for multiple documents. Active Markdown blocks
remain literal source until the caret leaves the line or block. Normal mode now
has bounded write/quit commands and contextual tips, while Enter after `{` adds
the configured indentation. Its user-facing name is now Command mode, with
common `i/a/I/A/o/O` insertion paths and clickable Insert, Save, Open, and Help
actions.
The latest menu refinement replaces the rejected compact utility strip with
the project-owner-selected Option A balanced shelf. Document, Rendering, and
Editing occupy equal columns with quiet dividers, native switches, and a
dedicated working-directory footer. Its title-bar trigger reads `Editor` with a
down arrow that turns up while the shelf is open. Inactive filenames remain
quiet text, while the active file joins a shallow raised surface with a small
round amber status dot and no heavy accent bar.
The balanced shelf now uses smaller typography, tighter rows, compact switches,
aligned values, and restrained rounded hover surfaces. The `+` control and tab
viewport share one title-strip allocation, keeping the first tab immediately
beside the new-tab action without adopting space-hungry angular tab geometry.
Dirty tab and window close now share one Outpost-styled unsaved-work alert.
Both routes offer Back to Editor, an explicit destructive discard action, and
a preferred Save action; window close applies the actions across all remaining
modified tabs. Untitled documents enter Save As, and closing proceeds only after
successful saves. The shared alert style is token-owned and independently
covered by the 18-test token suite.
Tab allocation is width-bounded so overflow appears before the permanently
reserved native window-control region.
Application quit now closes every saved or unchanged editor tab first, retains
only modified tabs, and presents one modal alert naming the unsaved documents.
Forced quit remains the explicit discard path. The fresh editor suite passes
73 model tests, six UI tests, strict Clippy, formatting, source audits, and the
optimized build.
Code, Config, and DSL documents now retain the same monospace font across
Insert, Command, and Visual modes. Raw Command/Visual modes continue to remove
syntax coloring without changing document typography. The editor suite passes
73 model tests and six UI tests after this correction.
Completed Ex commands now explicitly return to Command mode instead of relying
on incidental widget focus. Writes, opens, new tabs, and command failures no
longer enter Insert mode; the fresh editor suite passes 73 model tests and six
UI tests.
Primary document clicks return to normal Insert behavior, whose bottom bar is
hidden. `make editor-check` passes 26 model tests, strict Clippy, formatting,
source audits, and the release build. The latest feedback fix resolves relative
`:w` names against the document directory or user home, adds Open and Help to
the Command bar, and supports `gg`, `G`, and counted line jumps. Live inspection
confirmed the reported permission failure came from the editor's `/` process
working directory; the exact untitled `testfile` path case is now covered. The
latest refinement moves a File dropdown to the left,
keeps the active filename or Untitled state centered in the title bar, presents
Command mode as one `:` line with right-side Insert/Save/Open/Help/Quit actions,
dedents closing braces, and adds contextual single-line pairing plus `Ctrl+E`.
Open and Save As now use an in-process GTK chooser instead of the failing
portal-dependent native chooser, defaulting to the document directory or user
home and suggesting `Untitled.md` for a new document; the source audit prevents
`FileChooserNative` from returning. Opening backtick fences now pair once and
expand around the caret on Enter, while completed code
blocks use a dedicated continuous paragraph background. Format detection is
explicit and defaults new, recognized, and unknown filenames to Markdown.
The launcher name is now corrected in both the desktop entry and the shell's
authoritative Applications catalog. The editor uses a refined Menu control,
places multi-document filename tabs beside it in the native title bar, and
keeps the centered window title free of a duplicated filename. The later
project-owner refinement names that centered title `Outpost Editor` while the
launcher remains the concise `Editor`.
`make editor-check` passes 30 model tests; all 20 shell tests, strict shell
Clippy, the foundation validator, and the QEMU harness contract also pass.
The latest approved refinement keeps even a single filename tab visible,
removes Open's extension filter, adds the agreed practical Vim motion, edit,
search, file, tab, and all-buffer commands, and confines a rotating Emacs joke
to distinctive sequences without stealing ordinary editor shortcuts. Typing
the third opening backtick now immediately creates the blank fenced-code line
and closing fence with the caret inside. `make editor-check` passes all 32
editor tests, strict Clippy, the locked release build, formatting, and source
audits; the foundation validator and QEMU harness contract pass as well.
Read-only guest
inspection showed the review screenshot ran older commit `4e0ee92`, before the
clean-chrome commit; the running VM was not stopped or redeployed. Updated Rocky
visual and interaction review remains pending.

The latest visual refinement removes the raised Menu treatment and gives Menu
and every filename tab one flat title-tab language with the same baseline,
hover surface, and active underline. The active underline now spans the whole
document tab, including its close control. Completed fenced blocks return to
the document column with a quieter near-canvas background and neutral monospace
text instead of the wide gray slab and amber body text. `make editor-check`
passes all 32 editor tests, strict Clippy, formatting, source audits, and the
optimized build; the foundation validator and QEMU harness contract pass. No
running QEMU process was touched, and refreshed Rocky visual review remains
pending.

Automatic syntax coloring is now part of the Gate 5.1 editor checkpoint.
Fenced Markdown code is colored immediately, even while the caret keeps its
literal source visible; language hints win, unlabeled and incomplete fences use
conservative content detection, and generic coloring remains available when no
language can be named. Recognized source filenames and confidently detected
untitled code use the same dependency-free lexer and monospace presentation.
Keywords, types, strings, comments, numbers, constants, and functions receive
Unicode-safe derived tags without changing saved bytes. `make editor-check`
passes all 35 tests, strict Clippy, formatting, source audits, and the optimized
build; the foundation validator and QEMU harness contract pass. No QEMU process
was started, stopped, or redeployed; Rocky visual review remains pending.

The current list refinement adds paragraph-level hanging indentation, accented
bullet, number, and task markers, and compact list spacing. Tab and Shift+Tab
now nest or unnest the whole active list item, while Enter preserves nested
unordered, ordered, and task-list indentation. `make editor-check` passes all
37 tests, strict Clippy, formatting, source audits, and the optimized build.
The foundation validator and QEMU harness contract also pass. No QEMU process
was changed; refreshed Rocky visual review remains pending.

Ordered-list insertion now renumbers every later sibling at the same nesting
level while leaving nested child numbering and separate lists unchanged.
`make editor-check` passes all 38 tests, strict Clippy, formatting, source
audits, and the optimized build; the foundation and QEMU harness contract
checks also pass. No QEMU process was changed, and refreshed Rocky interaction
review remains pending.

Gate 5.1 wrapping is now always enabled through one persisted selector. Soft
wraps visually to the Window without changing source; Hard 80/100/120 inserts
real line breaks and continuously reflows ordinary prose while preserving
fences, tables, headings, quotes, lists, blank lines, and cursor position. Old
visual-width settings migrate to Soft to avoid unexpectedly rewriting existing
documents. All 84 editor model tests and 10 UI tests pass with strict Clippy,
formatting, source audits, and the optimized build; Rocky interaction review
remains pending.

The project owner accepted Gate 5.1 on 2026-12-12 after iterative Rocky visual
and interaction review and authorized a pull request containing the complete
current branch. Local bitmap previews are deferred to Gate 5.2. Gate 6 remains
open and is again the active implementation checkpoint after pull-request
creation.

Pull request #5 merged the accepted Gate 5.1 checkpoint and current Gate 6
foundation into `main` at `986b54f`. Gate 6 continues on
`hdae/6-policy-transparent-selinux` with an approved policy-transparent SELinux
slice. The OS and organization retain ownership of SELinux roles, types,
transitions, MLS levels, and MCS categories. Outpost observes the inherited
session context and never relabels or creates policy. An optional root-owned
machine policy may only restrict Workspace profiles, root, networking,
persistent shares, and required SELinux state; it cannot grant authority and
cannot be weakened by user configuration. Local platform contract tests are
the current evidence. Rocky targeted-enforcing validation now records the exact
inherited context, proves a trusted root policy can force network off, and
proves writable or unsatisfied policy stops the session. The VM was restored to
normal defaults with the temporary policy removed and `NRestarts=0`. The New
Workspace dialog now marks prohibited profiles and locked switches visibly.
Fresh Rocky compositor tests plus a real MLS-policy image remain the exact next
validation step.

The first resource-control feasibility probe rejected a cosmetic delegated
cgroup slice. PAM/logind moves Outpost from its system service cgroup into a
root-owned login-session scope, while the writable delegated subtree belongs to
the user manager. Outpost cannot move launchers across that boundary, and
same-user Host Access applications could alter or escape user-owned controls.
The existing supervisor tree remains authoritative for attribution, accounting,
and teardown. Reliable cgroup membership and limits now explicitly require a
later narrow privileged design; no cgroup implementation was added.

Editor preferences are now persisted independently for Document, Code, Config,
and DSL profiles in the user's Outpost config. Automatic mode follows the
detected profile, and changing modes immediately applies its indentation, tab
width, auto-indent, and wrapping preferences. Document text wraps on whitespace;
Code, Config, and DSL wrap on character boundaries. Legacy global preferences
migrate to all four profiles. `make editor-check` passes all 86 model tests and
12 UI tests with strict Clippy, formatting, source audits, and the optimized
build; Rocky interaction review remains pending.

The editor command shelf now uses smaller pill-switch tracks and thumbs that
match its compact controls without altering switches elsewhere in Outpost.
`make editor-check` continues to pass all 86 model tests and 12 UI tests with
strict Clippy, formatting, source audits, and the optimized build; refreshed
Rocky visual review remains pending.

Rocky review showed the shared user-priority GTK rule still restored the shelf
switches to 42 by 22 pixels. A shelf-only provider now follows that shared rule
at higher priority, preserving the requested 26 by 14 track and 10 by 10 thumb
without changing global switch geometry. Refreshed Rocky review remains pending.

New fenced blocks now leave the caret after the opening three backticks so a
language hint can be entered before the code body. Enter moves into the already
created blank body without adding another line, and the existing hint-first
syntax path colors the body accordingly. `make editor-check` passes all 38
tests, strict Clippy, formatting, source audits, and the optimized build; the
foundation and QEMU harness contract checks also pass. No QEMU process was
changed, and refreshed Rocky interaction review remains pending.

List presentation now uses positive paragraph indentation instead of a negative
hanging indent. Ordered lists are normalized after every source edit, so deleting
an item closes numbering gaps and indenting an ordered item with Tab starts an
independent nested sequence at `1.`. `make editor-check` passes all 39 tests,
strict Clippy, formatting, source audits, and the optimized build. Rocky visual
and interaction review remains pending; no QEMU process was changed.

Opening a file now replaces the active tab when it is an empty Untitled
placeholder. Named empty documents and untitled documents containing text remain
open and receive a separate tab for the opened file. `make editor-check` passes
all 40 tests, strict Clippy, formatting, source audits, and the optimized build.

Completed empty fences now remain visible as a padded one-line code surface
after the caret leaves them. Any text following the opening fence remains visible
as a small raised label above the body while the backtick markers hide normally.
`make editor-check` passes all 41 tests, strict Clippy, formatting, source audits,
and the optimized build; the saved Markdown source remains unchanged.

List presentation now leaves paragraph geometry to the document so literal
spaces or tabs always move nested bullets to the right. Enter creates the next
peer, and Tab on that item creates a child; ordered children normalize to
hierarchical markers such as `1.1.` and `1.1.1.` while deletion still closes
gaps. Empty fenced bodies use a higher-contrast surface so their retained blank
line remains visible below an optional raised label.

Command and Visual modes now remove all derived Markdown and syntax presentation
so the exact source is visible. Returning to Insert mode restores presentation
according to the unchanged per-document Live Rendering preference. The command
bar explicitly identifies the view as raw source. `make editor-check` passes all
41 tests, strict Clippy, formatting, source audits, and the optimized build.

Gate 5.1 now also includes per-tab editor modes in Menu. Automatic mode resolves
Document, Code, Config, or DSL from the filename first and conservative content
signals second; unknown and empty input remains Markdown-first Document mode.
Manual mode selection overrides detection for that tab without changing saved
source. JSON, YAML, TOML, and INI belong to Config, while SQL, GraphQL,
Makefiles, and Dockerfiles belong to DSL. `make editor-check` passes all 43
tests, strict Clippy, formatting, source audits, and the optimized build; the
foundation validator and QEMU harness contract also pass. Rocky visual and
interaction review remains pending, and no QEMU process was changed.

The mode review correction now treats a Markdown fence as decisive Document
evidence before scanning the fenced code, so an extensionless Markdown file such
as `testfile` remains Markdown-rendered. Mode choices live in a nested submenu;
the main menu exposes the current result immediately as, for example,
`Automatic · Markdown`. Both native popovers suppress their pointer arrows to
remove the reported top-left artifact. `make editor-check` passes all 44 tests,
strict Clippy, formatting, source audits, and the optimized build; the
foundation validator and QEMU harness contract also pass. Rocky visual review
of the nested menu remains pending, and no QEMU process was changed.

The menu summary is now reduced to the effective renderer alone (`Markdown`,
`Code`, `Config`, or `DSL`); Automatic remains available inside the Mode
submenu. GTK supplies rounded corners for native popovers by default, so both
editor menu surfaces now apply a scoped square-corner override consistent with
the Outpost title-bar tabs. Rocky visual review of this refinement remains
pending.

The editor window bar now dedicates its expandable center only to a
horizontally scrollable tab viewport. The visible centered title is removed,
the full startup directory is available in Menu, and a compact tab chooser
appears only when the tabs overflow. Native minimize, maximize, and close
controls occupy a separate non-expanding end region, so additional tabs cannot
push them out of the window. `make editor-check` passes all 54 tests, source
audits, strict Clippy, formatting, and the optimized build; the foundation and
QEMU harness contract checks pass as well. No QEMU process was changed.

Distinctive Emacs chords now run through the editor's capture-phase key
controller, and the initial `Ctrl+X` is retained instead of leaking into GTK's
text handling before `Ctrl+F`, `Ctrl+S`, or `Ctrl+C` arrives. Completed Emacs
sequences rotate the existing intervention quips, including “Friends don't let
friends use Emacs,” while unrelated single-key shortcuts retain their normal
behavior. `make editor-check` passes all 54 tests, source audits, strict Clippy,
formatting, and the optimized build; the foundation and QEMU harness contract
checks pass as well. No QEMU process was changed.

The initial `Ctrl+X` Emacs prefix now immediately reveals a status-bar quip and
the available second chords instead of appearing to do nothing. Completing or
abandoning the prefix clears that temporary hint; a recognized full chord still
opens the rotating intervention message. `make editor-check` passes all 54
tests, source audits, strict Clippy, formatting, and the optimized build; the
foundation and QEMU harness contract checks pass as well. No QEMU process was
changed.

Filename tabs now cap their visible label at 15 characters and use a middle
ellipsis so the filename prefix and extension remain recognizable. The full
current filename remains available in the tab tooltip and the longer overflow
chooser label. `make editor-check` passes all 54 library tests, both title-bar
tests, source audits, strict Clippy, formatting, and the optimized build; the
foundation and QEMU harness contract checks pass as well. No QEMU process was
changed.

Rendered unordered-list bullets now use a slightly larger 65-percent marker
scale with a reduced optical rise, improving legibility without competing with
the list text. Raw and saved Markdown markers remain unchanged. `make
editor-check` passes all 54 library tests, both title-bar tests, source audits,
strict Clippy, formatting, and the optimized build; the foundation and QEMU
harness contract checks pass as well. No QEMU process was changed.

Document mode now recognizes source-authoritative GFM tables and Markdown image
references. Valid tables require a matching delimiter row, keep the active row
literal, continue rows on Enter, navigate cells with Tab and Shift+Tab, and add
a body row from the final cell. Image references present both alt text and the
target without implicit network access; actual bitmap previews remain pending
because the GTK source buffer must not receive replacement characters. Setext
headings, thematic breaks, nested quote markers, and web/email autolinks share
the same derived presentation path. `make editor-check` passes all 65 model
tests, source audits, strict Clippy, formatting, and the optimized build. The
foundation and QEMU harness contract checks pass as well; no QEMU process has
been changed.

Completed GFM tables now present as one aligned native table rather than a
stack of shaded source rows. Column spacing is derived from the widest source
cell, separators are subdued, and the structural dash row is hidden until its
source is active. The source buffer remains unchanged and an active row still
returns to literal Markdown. `make editor-check` passes all 67 model tests,
both title-bar tests, strict Clippy, formatting, source audits, and the optimized
build. Rocky visual review remains pending, and no QEMU process was changed.

Command-line input now sits directly beside `:` and uses native GTK inline and
popup completion while typing. Completion covers the supported Ex commands and
filesystem entries, including extensionless files; Tab accepts the longest
unambiguous prefix. Relative path discovery follows the same active-document or
home-directory rule as open and save. `make editor-check` passes all 47 tests,
strict Clippy, formatting, source audits, and the optimized build; the
foundation validator and QEMU harness contract also pass. Rocky interaction
review remains pending, and no QEMU process was changed.

Path completion is now deliberately quiet: `:o ` and a trailing directory
separator show no file dump, dotfiles appear only when the filename prefix
begins with `.`, and the popup is content-width with at most eight results.
Command completion, inline completion, and Tab acceptance remain available.
`make editor-check` passes all 48 tests, strict Clippy, formatting, source
audits, and the optimized build; the foundation validator and QEMU harness
contract also pass. Rocky interaction review remains pending, and no QEMU
process was changed.

Tab completion now follows shell stopping points for command names and every
supported file-taking Ex command. The first Tab advances only through the
longest shared prefix or directory boundary, so `t` becomes `test` when
`testfile` and `testdir/` both exist; the next Tab reveals those choices in the
compact popover above the Command line. Inline suggestions no longer bypass
that ambiguity boundary. `make editor-check` passes all 51 tests, strict
Clippy, formatting, source audits, and the optimized build; the foundation
validator and QEMU harness contract also pass. Rocky interaction review remains
pending, and no QEMU process was changed.

The editor menu now presents document actions as quiet borderless rows with
hover-only emphasis, while section labels, toggles, and indentation controls
retain their distinct native semantics. A compact `+` in the title bar creates
a new document and appears in the requested Menu, `+`, filename-tab order.
`make editor-check` passes all 51 tests, strict Clippy, formatting, source
audits, and the optimized build; the foundation validator and QEMU harness
contract also pass. Rocky visual review remains pending, and no QEMU process
was changed.

Explicit Command completion choices now open above the command entry's left
edge instead of in the document center. The right-side Insert, Save, Open,
Help, and Quit actions are transparent text at rest and gain a restrained
mineral hover surface, amber underline, and soft text glow only on interaction.
`make editor-check` passes all 51 tests, strict Clippy, formatting, source
audits, and the optimized build; the foundation validator and QEMU harness
contract also pass. Rocky visual review remains pending, and no QEMU process
was changed.

The explicit completion popover is now non-modal, avoiding GTK's automatic
keyboard grab, and neither it nor its pointer-selectable rows enters the focus
chain. Opening choices with the second Tab immediately restores the caret to
the Command entry, so typing can continue without first clicking the input or
dismissing the list. `make editor-check` passes all 51 tests, strict Clippy,
formatting, source audits, and the optimized build; the foundation validator
and QEMU harness contract also pass. Rocky interaction review remains pending,
and no QEMU process was changed.

Restoring Command-entry focus now uses GTK's focus-without-selection path both
when choices open and after a pointer-selected completion. The existing text
and caret remain intact, so the next typed character extends the command rather
than replacing the selected line. `make editor-check` passes all 51 tests,
strict Clippy, formatting, source audits, and the optimized build; the
foundation validator and QEMU harness contract also pass. Rocky interaction
review remains pending, and no QEMU process was changed.

The editor now captures one immutable startup working directory for relative
open, save, Save As, chooser, and completion behavior. A shell launch retains
its actual current directory; the Applications supervisor explicitly launches
the editor from the user's home. Opening another document never changes this
base, while absolute paths and direct saves to an existing filename remain
unchanged. The title bar keeps `Outpost Editor` and shows the full absolute
startup directory as a subdued subtitle rather than abbreviating home as `~`.
`make editor-check` passes all 52 tests, strict Clippy, formatting, source
audits, and the optimized build. The foundation validator and QEMU harness
contract also pass. The Linux-only workspace-supervisor test binary is not
host-runnable on macOS; its launcher wiring remains covered by the source audit
pending the Rocky build. Rocky interaction review remains pending, and no QEMU
process was changed.

The editor menu now exposes native switches for Live Rendering and Auto-indent,
an explicit Spaces/Tabs selector, and a numeric indent size that also sets the
visual tab stop. Disabling Auto-indent makes Enter insert only a newline while
manual Tab and Shift+Tab remain available. Raw Command and Visual modes use a
block overwrite cursor and continue to suppress rendered Markdown. Counted Vim
yanks and pastes (`3yy`, `4p`, and `2P`) use a deterministic per-tab register;
yanks also copy to the Outpost Wayland clipboard, while Vim delete and change
operations cut to both destinations. `make editor-check` passes all 53 tests,
strict Clippy, formatting, source audits, and the optimized build. Rocky visual
and interaction review remains pending, and no QEMU process was changed.

Loaded documents now render completely while the caret occupies absolute
top-left offset zero. That position is a persistent safe rendered space, so
returning to it does not reveal the first line; any other caret position uses
normal source reveal. Menu now includes a persisted Line wrapping switch,
enabled by default and applied per tab.
`make editor-check` passes all 54 tests, strict Clippy, formatting, source
audits, and the optimized build. Rocky visual and interaction review remains
pending, and no QEMU process was changed.

Rendered unordered-list markers now use a compact, raised dot-like treatment
instead of the previous enlarged star-shaped asterisk. The saved Markdown and
raw Command view still expose the exact original `*`, `-`, or `+` marker.

Rendered GFM tables now use aligned columns, a distinct ruled header, stronger
column dividers, and consistent row surfaces. Derived padding is attached only
to existing trailing whitespace or a structural separator, never a cell's last
letter, so words remain contiguous and compact tables align without rewriting
their Markdown. `make editor-check` passes all 68 model tests, both title-bar
tests, strict Clippy, formatting, source audits, and the optimized build.
Rocky visual and interaction review remains pending; no QEMU process changed.

Project-owner review clarified that table presentation must be an actual cell
grid rather than decorated source rows. Inactive GFM tables now render as a
native GTK grid with bordered header and body cells and shared column sizing.
Every part of the derived grid accepts the same click-to-edit action, revealing
the entire raw table and returning focus to the source view. The final pipe and
one following blank or pipe-led line remain in the raw editing region so a new
row can be started without an intermediate rerender. Command mode remains raw,
the previous letter-spacing approximation is removed, and saved Markdown
remains unchanged. `make editor-check` passes all 71 model tests, both title-bar
tests, strict Clippy, formatting, source audits, and the optimized build.

The Editor now uses a dedicated application icon instead of the generic
monochrome text-editor theme icon. Its restrained charcoal field, warm paper,
and muted earth-tone details retain the original layered composition without
the previous highly saturated, playful palette.
The same `outpost-editor` icon is embedded in the shell, used by running-window
state and the Applications catalog, named by the desktop entry, and installed
into the hicolor theme for other launchers.

The project owner accepted the Gate 5 Overview, Applications, Files, Search,
and Settings mockups on 2026-12-08 as the authoritative Outpost visual
architecture and directed the project to build them. They are retained under
`design/architecture/`. The project owner then closed the static design
checkpoint, accepted the Date/Time and Notifications reference, requested no
more mockup generation, and directed that remaining states be proved in the
runnable implementation. Existing permission and recovery images remain
retained as supporting Gate 5 implementation inputs.

The first runnable Gate 5 theme checkpoint now implements the accepted visual
architecture rather than the earlier Gate 4 scaffolding: the compositor owns a
native mineral Overview with complete live Workspace framebuffers and shared
render/input geometry, while GTK 4 owns the 64-pixel rail and Applications,
Files, Search, Settings, Date/Time, and Notifications panels. The terminal,
browser, and file launch path remains bound to the originating Workspace's
private Wayland connection. This is an implementation checkpoint, not Gate 5
technical passage or acceptance.

Project-owner review further refined the Overview presentation: the background
now derives from the accepted mockup itself so its upper-left and lower-right
gold seams retain the accepted position and intensity. Idle Workspace panes use
a thin subdued yellow perimeter; the bright yellow perimeter, broad yellow
back-glow, and larger circular close control all follow hover and remain in the
pane inset without covering or being clipped by the authoritative live
Workspace pixels. The canonical wallpaper now softens the mineral-fold
transitions and carries only faint, low-contrast ribbons through the center so
the composition has depth without competing with the live Workspace views.

Confirmed project-owner direction now includes:

- the product is named Outpost;
- the main always-live Workspace page is named Overview;
- every gate provides a runnable demonstration for approval or rejection;
- the first real runtime demonstration is Rocky Linux 10 AArch64/ARM64 in QEMU
  on macOS from the Rocky cloud QCOW image;
- Overview always shows live Workspace framebuffers;
- Workspace is the only user-visible term for an application environment;
- tiled/floating and pointer-focus behavior are configurable, and tiled windows
  cover the full work area;
- all applications and descendant processes in a Workspace run inside that
  Workspace's single isolation container;
- remote API AI providers come first, with local settings and root/central
  overrides; and
- Gate 6 uses direct Outpost child Workspace supervisors and Linux namespace
  primitives without Bubblewrap or per-Workspace systemd services;
- New Workspace creation offers Host Access, Ephemeral, and Sandboxed profiles,
  each with an `Allow root access` switch, and defaults to Host Access with root
  blocked through inherited `PR_SET_NO_NEW_PRIVS`; and
- the former Gate 7 is decomposed into five demonstration gates.

## Gate 6 design checkpoint

Active skill: `hdae-development`

Skill path: `.agents/skills/hdae-development/SKILL.md`

Reload after context shift: required

Active gate: Gate 6 Workspace isolation and policy foundation. Its approved
threat-model boundary remains a human QEMU checkpoint. Sealed policy, direct
Workspace supervisors, disposable namespaces, isolated networking, explicit
folder shares, clipboard isolation/history, policy-transparent SELinux, and
restrict-only root policy are implemented; the complete gate is still partial
pending the project-owner Rocky QEMU checkpoint. The criterion-by-criterion
closeout audit and missing hostile probes are complete.

The remaining product correction is implemented and deployed: the main New
Workspace dialog keeps only profile selection and the root switch. Host Access
uses normal host networking and has no isolation subdialog. Ephemeral and
Sandboxed open a dedicated isolation subdialog containing Network Access and
validated absolute read-only/read-write folder shares. The selected shares
persist in preferences, enter the requested policy before sealing, and purge
when a disposable Workspace closes. All 79 compositor tests and strict
all-target Clippy pass in Rocky; the rebuilt session and network broker are
active with `NRestarts=0`. The unchanged platform machine-policy symlink test
passes locally but reveals a pre-existing Rocky-specific `O_NOFOLLOW` failure
when run directly in the guest. Project-owner visual and interaction review of
the dialog remains the Gate 6 checkpoint.

The project-owner review refinement makes `Allow root access` on by default for
new Workspaces while preserving restrict-only machine policy: a policy that
prohibits root forces the switch off and locked. The main-dialog footer now
uses one shared geometry path for drawing and hit testing, with centered labels,
equal height, a consistent gap, and a 24-pixel bottom/right inset.

Rocky interaction review exposed that a valid shared-folder path with a trailing
slash passed the existence check but was rejected by the normalized policy
contract, leaving no share selected and therefore no writable toggle. Folder
input is now canonicalized before policy creation, `/` remains prohibited, and
the selected normalized share can toggle between read-only and read/write.

Follow-up review showed the writable action was still coupled to row selection:
focusing the path field cleared the selected row and disabled the control. The
isolation dialog now keeps an explicit share-access choice. It can be set before
adding a folder and becomes that folder's initial access, or it updates the
currently selected folder directly. A machine policy that prohibits writable
shares continues to deny the transition.

Live Sandbox review confirmed the earlier share model exposed host folders only
under `/run/outpost/shares/<id>` and then established private writable mounts,
so selecting host `/tmp` did not replace Workspace `/tmp`. Folder shares now
seal separate host-source and Workspace-destination paths. The runtime prepares
and pins the host source before namespace setup, establishes the private home,
runtime, `/tmp`, and `/var/tmp` mounts, then applies explicit share bindings
last so an intentional `/tmp` destination wins. `/dev`, `/proc`, `/run`, and
`/sys` destinations remain prohibited.

Last evidence: the retained Rocky VM passes the live clipboard security-context
matrix. Host Access Workspace 1 copied a unique marker that pasted into a
second Host Access Workspace through the shared host context. The same marker
did not paste into Sandboxed Workspace 3; that Workspace produced an
independent private entry containing only its own marker. Restart retained the
host history, removed the disposable context, restored Workspace 3's sealed
Sandboxed policy, and left the session active at `NRestarts=0`. In addition,
all 71 compositor tests, 19 shell tests, and 16 token tests pass on Rocky,
including the
clipboard cache's mode-`0600` atomic round trip, bounds rejection, oldest-first
pruning, strict context separation, immediate disposable purge, and
stale-disposable purge on session restart. Strict all-target Clippy and the
optimized AArch64 builds pass. The cache is wired to explicit Wayland clipboard
selection only; primary selection remains uncaptured. A compact clipboard rail
control now presents the full bounded history in a scrollable Workspace popup,
supports reselection and clear-history, and groups the lower rail as a compact
two-column status cluster with a full-width date card and separated power
control. Clipboard history commands authenticate the actual compositor-owned
shell PID with `SO_PEERCRED`; a same-user application cannot select another
Workspace by forging a command argument. The exact release compositor and shell
binaries are deployed to the running Rocky VM.

The lower rail now separates date/time, status, and power clearly. Status items
occupy one centered vertical line of 28-pixel controls with 18-pixel symbols
inside a 38-pixel-wide content-sized recessed tray; its embossed container
grows naturally with the number of present icons. Date/time remains borderless outside the tray,
and power is a larger standalone circular control below it. The clipboard popup
remains a left-indented scrollable table with current-paste highlighting,
ellipsized text, and decoded image thumbnails plus MIME and byte-size metadata.
The authenticated shell-only history boundary and existing popup switching are
unchanged. The updated release shell is deployed to Rocky; all 19 shell and 16
token tests, strict all-target Clippy, and the optimized AArch64 build pass.

The first Gate 6 design draft is in `docs/GATE-6-ISOLATION.md`. It records the
process tree, profile and switch matrix, threat boundaries, folder-share
capabilities, fail-closed behavior, lifecycle, audit, recovery, and
criterion-by-criterion Rocky verification contract without claiming runtime
implementation.

The isolated network mechanism is a narrow authenticated privileged broker
using a kernel veth and fixed filtering template. Isolation-defining runtime
configuration is immutable: changing profile, root, networking, or folder
shares requires a confirmed Workspace stop and restart so no live process can
retain an old boundary or file descriptor.

Deferred follow-up boundaries: application portals/devices, agent authority,
central managed policy, privileged cgroup controls, SELinux login/session
transitions, and a guarded filesystem profile now live in deferred Gates 6.1
through 6.6. They are not acceptance criteria for the current Gate 6.
GNOME Software
compatibility is deferred: Gate 6 retains the underlying disposable filesystem
and namespace-root capabilities without exposing host PackageKit.
Sandboxed Network Access on is outbound-only with host, LAN, and peer
Workspaces denied. Explicit read-only and read-write host-folder shares are
supported; read-write shares are the sole intentional persistence exception
for disposable profiles.

The native New Workspace dialog seals profile, root, and network choices before
supervisor startup. Kernel enforcement now applies private user, mount, PID,
IPC, UTS, and optional network namespaces, disposable writable paths, root
blocking, fixed outbound-only Sandboxed networking, and descriptor-pinned
read-only/read-write folder shares. The Rocky share probe proves mount flags,
denied read-only writes, persistent granted read-write changes, and pre-start
symlink rejection. Disposable Workspaces now also receive a recursively
read-only undeclared host view; the expanded Rocky namespace probe proves
`EROFS` for undeclared writes, zero capability sets and denied sudo/namespace
creation when root is blocked, successful host sudo when Host Access root and
networking are enabled, and namespace-root authority for disposable and
network-off domains. Host Access/root-enabled/network-off now uses an
unprivileged user namespace plus a loopback-only network namespace: UID 0 maps
only to host UID 1000, host-root files and host-network namespace entry remain
  denied, and no privileged helper is installed. Exact next action: project-
owner review of the reduced Gate 6 Rocky QEMU demonstration. Persistent,
user-reselectable history captures explicit clipboard copies only, not primary
selection; Host Access Workspaces share one context, while every disposable
Workspace has a private context purged on removal. The accepted limits are 100
entries per context, 10 MiB per entry, and 250 MiB total with oldest-first
pruning, private mode-`0600` atomic storage, and no encryption-at-rest
requirement. Application windows never move across Workspaces. Deferred Gates
6.1 through 6.6 own the removed capabilities without expanding Gate 6.

## Last evidence

- Reduced Gate 6 closeout audit -> fresh Rocky tests pass for the Workspace
  library (12), Ptyxis adapter (1), supervisor (11), and strict all-target
  Clippy. The supervisor now adopts daemonized Host Access descendants as a
  child subreaper and bounded shutdown terminates and reaps even a separate-
  session descendant. The namespace probe verifies private home, `/tmp`,
  `/var/tmp`, `/dev/shm`, and runtime tmpfs mounts plus absent restart markers
  for both disposable profiles. The share probe adds post-start source-path
  replacement and proves the mounted pinned inode remains authoritative. The
  network probe adds absent external IPv6, IPv4/IPv6 loopback in network-off,
  broker-loss teardown, and stale cleanup. All three live probes pass. The
  installed supervisor hash matches the rebuilt release binary; session and
  broker services are active with `NRestarts=0`.

- Empty-startup QEMU readiness -> the compositor now publishes its Overview
  readiness marker after the single empty Workspace rail and framebuffer are
  live, without waiting for removed Gate 4 demo clients. The harness checks
  durable session infrastructure rather than mutable window/surface counts and
  prints explicit guest state before cleanup on a real timeout. A fresh Rocky
  run reached the normal persistent review wait, remains active at
  `NRestarts=0`, and passes all 71 compositor tests, strict all-target Clippy,
  and the QEMU harness contract.

- Natural scrolling direction -> the persisted `natural-scroll` preference and
  existing UI remain unchanged, but the compositor now passes that boolean
  directly to libinput instead of negating it. Enabled therefore selects
  libinput natural scrolling and disabled selects conventional scrolling. All
  71 compositor tests and strict all-target Clippy pass; the optimized AArch64
  compositor is deployed to the running Rocky VM.

- Sandboxed DNS -> the privileged broker derives a bounded exact IPv4 resolver
  set from `/etc/resolv.conf`, rejects unusable entries, and inserts only TCP
  and UDP port 53 exceptions ahead of its private-address drops. In live
  Sandboxed Workspace 3, Google name resolution and HTTPS succeed while HTTP to
  `10.0.2.2` is still denied. All 23 Workspace tests, strict Clippy, and the
  optimized AArch64 build pass; both services are active at `NRestarts=0`.

- Disposable Browser compatibility -> each disposable launch now receives an
  independent private Firefox profile with the selected scale and appearance,
  while its transferred Wayland descriptor remains the only compositor
  authority. All 20 Workspace tests and doc-tests, strict all-target Clippy,
  and the optimized AArch64 build pass. Two live Sandboxed launch requests
  register two visible `Mozilla Firefox` windows rather than a profile-lock
  dialog; the session remains active at `NRestarts=0`. A bounded GNOME Software
  probe proved that a private session bus with host PackageKit denied maps no
  window, even with its PackageKit plugin blocked. That experiment was removed;
  the healthy browser build is deployed and Software needs a product decision
  rather than implicit host package authority.

- Cross-Workspace Browser routing -> Firefox's desktop-global remote-instance
  lookup could send a first launch toward a browser already running in another
  Host Access Workspace. Each Host Access supervisor now establishes its own
  stable-profile Firefox instance on the first Browser launch and routes later
  launches only to that profile; disposable launches retain separate private
  profiles and `--no-remote`. The clean live sequence Workspace 1, Workspace 3,
  Workspace 1, Workspace 3 produces two visible Firefox windows in each exact
  Workspace state file. All 20 Workspace tests and doc-tests, strict all-target
  Clippy, and the optimized AArch64 build pass; the deployed session remains
  active at `NRestarts=0`.

- Overview pointer-focus regression -> the shared pointer-motion path continued
  hit-testing scaled live Workspace views while Overview owned the visible
  interaction, allowing Pointer focus to change beneath the hover overlay.
  Client pointer routing is now enabled only in Work mode; Overview card hover,
  selection, and close geometry remain unchanged. All 65 compositor tests,
  strict all-target Clippy, the optimized AArch64 build, and diff checks pass.
  The corrected compositor is live with three shells, both active supervisors,
  and `outpost-session.service` active at `NRestarts=0`.

- Host Access Firefox regression -> the Workspace-supervisor migration retained
  each launch's private Wayland descriptor but dropped the named display that
  Firefox's remote helper also requires. The compositor now passes its display
  name through supervisor startup and only Host Access Firefox receives it;
  disposable Workspaces retain descriptor-only compositor access. All 18
  Workspace and 64 compositor tests, strict all-target Clippy, optimized
  AArch64 builds, and diff checks pass. Two live Host Access launch requests
  register two visible Firefox windows and the shared VM remains active at
  `NRestarts=0`. A Sandboxed Firefox launch still exits without a window and is
  recorded as remaining Gate 6 work rather than weakening its display boundary.

- Disposable application appearance -> a Sandboxed Workspace's private home
  correctly hid the host GSettings database and user-priority GTK stylesheet,
  which made Ptyxis light and restored its rounded client-side titlebar corner.
  The versioned Workspace launch request now carries the selected dark/light
  appearance and writes only a disposable keyfile plus shared Outpost GTK CSS
  inside the isolated home. No host configuration, user bus, or upstream patch
  is exposed. All 16 Workspace and 64 compositor tests, strict all-target
  Clippy, optimized AArch64 builds, and diff checks pass. Live Sandboxed state
  reports Outpost dark mode, dark Ptyxis/Text Editor styles, and zero-radius
  window/header selectors; two terminals retain Bash children and the system
  session is active at `NRestarts=0`.

- Disposable application launches -> Ptyxis 47.13 attempted to use the absent
  host user-systemd bus from a Sandboxed Workspace's intentionally private
  runtime directory. Disposable profiles now give Ptyxis a narrow
  Outpost-owned scope adapter that accepts only its exact generated
  `systemd-run --user --scope` invocation and execs the shell directly inside
  the existing Workspace tree; Host Access behavior is unchanged and no
  dependency is patched. A live Rocky Sandboxed terminal now has the exact
  supervisor -> Ptyxis -> Ptyxis agent -> Bash tree and one visible terminal
  window. Text Editor launches now pass `--new-window`; two live launch requests
  produce two distinct windows. All 15 Workspace tests and doc-tests, strict
  all-target Clippy, optimized build, QEMU harness, and diff checks pass. The
  system Outpost session is active at `NRestarts=0`.

- Overview Workspace status -> hovering a live Workspace now presents a compact
  label/value status panel with profile, live app-instance count, complete
  descendant-process count, process-tree CPU and RSS memory, truthful root
  boundary, and network state. Apps are the live direct children owned and
  reaped by the Workspace supervisor; Processes are every deeper descendant,
  excluding the supervisor itself. A shared background pass updates all active
  Workspace caches once per second, so hover reads an already-current value and
  never starts with a sampling placeholder. Only a visible status panel causes
  redraw. The overlay
  remains in the existing authoritative Overview path with the accepted
  46-percent scrim and 180-millisecond fade. All 64 Rocky compositor tests and
  strict Clippy pass; the optimized AArch64 build is deployed in the retained
  VM with the session active at `NRestarts=0`.

- Workspace process reaping -> the supervisor receives `SIGCHLD` through a
  blocking `signalfd` included in its existing event wait, immediately drains
  `waitpid(-1)`, and restores ordinary `SIGCHLD` delivery in each launched
  application before `exec`. The earlier implementation waited only on
  recorded application roots, allowing an orphaned Ptyxis agent adopted by PID
  1 to remain defunct. The corrected PID-1 reaper collects both roots and all
  adopted descendants. A deterministic Linux subreaper regression proves the
  signal wake and collects both an application root and its orphaned
  descendant. All 23 Workspace tests, strict all-target Clippy, and the
  optimized AArch64 build pass. The exact supervisor binary is deployed; the
  session is active at `NRestarts=0` and begins with no defunct Ptyxis agents.

- Host Access air-gapped namespace root -> the retained Rocky namespace probe
  and live session probe both pass for Host Access/root-allowed/network-off.
  The supervisor is UID 0 only inside a user namespace mapped to host UID 1000,
  retains the host mount and PID namespaces, receives distinct user and
  loopback-only network namespaces, cannot read `/root` or enter the host
  network namespace, and keeps `NoNewPrivs: 0` for unrestricted authority only
  inside that namespace. No privileged helper or file capability was installed;
  the live Outpost session remains active without restart.

- Empty startup baseline -> Outpost now starts its configured Workspaces and
  rails without automatically launching the former counting Ptyxis terminal or
  animated Firefox page. User-initiated application launching is unchanged,
  and startup removes the obsolete demo HTML, terminal-grid, and workload-PID
  files. All 62 Rocky compositor tests and strict Clippy pass; the optimized
  AArch64 compositor is live with no demo Ptyxis or Firefox process and
  `outpost-session.service` active at `NRestarts=0`.

- Overview footer alignment correction -> Search, New Workspace, and Settings
  now share one 48-pixel-high baseline with content-aware widths and centered
  icon/label groups. Hover and click ownership use those exact rectangles, so
  Settings no longer overflows or appears lower than its peers. Hover uses a
  borderless elliptical mineral glow that fades fully transparent instead of
  reconstructing a rounded button. The glow is centered on the visible glyph
  row rather than the taller click target. All 62 Rocky compositor tests and
  strict Clippy pass; the optimized AArch64 compositor is live in the shared
  VM with `outpost-session.service` active and `NRestarts=0`.

- Dynamic Overview placement refinement -> the layout no longer reserves the
  removed heading and caption space. At 1280x800, three Workspaces use a
  centered two-plus-one grid and four use a balanced two-by-two grid, both with
  complete 432x270 live views. The three footer actions use their exact click
  rectangles for a restrained borderless glow state, and chrome transitions
  force complete output damage. All 18 core and 62 compositor tests plus strict
  Clippy pass on Rocky; the optimized AArch64 compositor is live in the shared
  VM with four Workspace shells, two clients, zero pending surfaces, Overview
  active, and `NRestarts=0`.

- Dynamic Overview ratio correction -> the shared viewport calculator now
  chooses grid dimensions and card size together, preserving the complete
  16:10 Workspace framebuffer instead of reducing height after width selection.
  A regression covers one through twelve Workspaces and fixes the exact three-
  Workspace 1280x800 layout at three 320x200 views. All 18 core and 62
  compositor tests plus strict Clippy pass on Rocky; the optimized AArch64
  compositor is live with four Workspace shells and `NRestarts=0`.

- Compact status placement -> Audio, Wi-Fi, Battery, Power, and Date/Time now
  open at one shared bottom-left Workspace anchor, eight pixels beside the rail
  and above the lower edge. Tooltips and workflow panels retain their existing
  placement. Sixty-two Rocky compositor tests and strict Clippy pass; the
  optimized AArch64 compositor is live in the single shared VM with two
  shells, both representative clients, and `NRestarts=0`.

- Compact status one-click handoff -> the lower-rail popovers no longer use a
  GTK autohide grab, so one click transfers directly from an open status popup
  to Audio, Wi-Fi, Battery, Power, or Date/Time while the prior popup
  crossfades away. Compositor-owned outside dismissal remains unchanged.
  Eighteen shell tests and strict Clippy pass locally and on Rocky; the
  optimized AArch64 shell is live in the single shared VM with two shells, both
  representative clients, an active session, and `NRestarts=0`.

- Final rail and panel refinement -> workflow panels now cap at the smaller of
  640 logical pixels or 80 percent of output height and scroll vertical
  overflow. Settings spacing and wrapping are expanded without changing the
  panel width or 64-pixel rail. The lower status cluster uses centered
  36-pixel controls, 19-pixel icons, and two-pixel spacing; its Audio, Wi-Fi,
  Battery, Date/Time, and confirmed Power/Restart surfaces are compact popups
  rather than workflow modals. All nine fixed controls use normalized embedded
  24x24 symbolic SVG resources. Sixteen token, 18 shell, and 62 Rocky
  compositor tests pass; strict Clippy, formatting, diff checks, and optimized
  AArch64 builds pass. The verified release is live in the single shared QEMU
  VM, where a 1280x800 capture confirms the unchanged rail, centered top
  controls, compact lower cluster, and power control.

- Gate 5 final platform matrix -> 17 core, 15 token, 16 shell, 6 platform,
  2 extension-control, and 59 compositor tests pass; strict Clippy and optimized
  ARM64 builds pass and are deployed in the single shared VM. Live permission
  requests demonstrated deny, allow-once, unavailable, and retry with no
  ambient grant. Standard notifications and both portal services are active.
  The example extension demonstrated disabled refusal, enable/start, forced
  crash containment, failed status, retry, stop, and return to disabled.
  Accessibility toggles and bounded launch failure passed; Ptyxis and Firefox
  remained live, compositor RSS was 80,556 KiB at 14.5 percent of one vCPU,
  and the service remained active with `NRestarts=0`. The subsequent forced
  restart probe recovered a fresh compositor, both Workspace shells, both real
  clients, zero pending surfaces, and a 49,805-microsecond absolute maximum
  render time with the one expected restart.

- Settings default-direction correction -> Dark, Floating, Pointer, and
  Efficient are consistently the right-hand choices in binary segmented
  controls. Pointer is now the core and persisted-preference fallback for a
  fresh Workspace. Forty-eight Rocky compositor tests, 14 Rocky shell tests,
  17 core runtime tests, strict Clippy, optimized builds, and diff checks pass.
  The release is deployed in the single review VM; both Workspaces use Pointer
  focus and the active session reports `NRestarts=0`.

- Complete Settings persistence audit -> every exposed preference was changed
  to a non-default value in the authoritative Rocky VM, the Outpost session was
  restarted, and the persisted file, both shell environments, and compositor
  runtime retained the full matrix. The service remained active with
  `NRestarts=0`, and the exact original configuration was restored afterward.
  The reported focus concern was explained by intentional per-Workspace state:
  Workspace 1 was Click while Workspace 2 was Pointer. A newly created
  disposable QEMU overlay still begins with defaults; that is VM lifecycle,
  not a failed in-VM preference write.

- Settings choice-presentation correction -> Application Scale, Toast Location,
  and Toast Duration now share one dropdown implementation with stable
  192-pixel geometry and accepted-command state updates. The remaining Settings
  controls were audited and retain segmented, switch, or slider presentation
  only where the interaction and labels fit. Twelve shell tests, twelve token
  tests, strict Clippy for both crates, formatting, and diff checks pass. Three
  fresh Rocky QEMU launches built the optimized AArch64 compositor and shell
  and reached the direct desktop; the host Cocoa process then exited with
  status 1 before visual review, so live geometry acceptance remains pending.

- Animated floating snap checkpoint -> floating drags now retain the existing
  release-only placement while adding a compositor-owned three-pixel
  mineral-gold outline. It interpolates to the target over 160 milliseconds,
  never resizes the client during preview, and is removed as soon as the
  pointer leaves the edge zone. Project-owner review accepted the 24-pixel side
  half-screen zones and requested a usable top strip split into upper-left
  quarter, center maximize, and upper-right quarter. That strip is now 16
  pixels deep with a negative regression check at 20 pixels. Seventeen Rocky
  core tests, 43 compositor tests, both strict Clippy runs, and the optimized
  AArch64 build pass. The release is deployed in QEMU with `NRestarts=0` for
  renewed top-edge interaction review.
- Natural-scrolling correction -> the Settings choice is now one GTK switch
  and remains enabled by default. The compositor corrects the previously
  reversed Outpost-to-libinput direction mapping, so On now means content moves
  with the fingers and Off provides conventional wheel direction. Forty-one
  Rocky compositor tests, twelve shell tests, strict Clippy, and release builds
  pass. Both toggle states were exercised through the live protocol; enabled
  persisted across restart and the session remains active with `NRestarts=0`.
- Configurable application-scale checkpoint -> Settings now exposes Small,
  Comfortable, and Large application-density presets at 85, 100, and 115
  percent. Comfortable is the default; the previous 90-percent preference
  safely normalizes to it. The preference persists independently of Desktop
  Zoom and never changes the 64-pixel rail. Forty-one Rocky compositor tests,
  twelve shell tests, strict Clippy, and release builds pass. Every preset was
  exercised over the live versioned protocol and matched both the standard GTK
  text scale and Workspace Firefox profile; Comfortable was restored and the
  service remains active with `NRestarts=0` for project-owner review.
- Compact application-density checkpoint -> supported GTK application headers
  are reduced from 40 to 34 pixels, header controls from 28 to 24 pixels, and
  application fonts to 10 point with a 90-percent text baseline; Firefox uses
  the same 90-percent compact UI baseline. The 64-pixel rail and its controls
  are unchanged. Twelve token tests, 40
  Rocky compositor tests, strict Clippy, and the Rocky release build pass. The
  deployed QEMU session reports `text-scaling-factor=0.9`, Firefox receives
  `layout.css.devPixelsPerPx=0.9`, the controlled Ptyxis terminal remains above
  the required minimum at 109x29, and the service is active with `NRestarts=0`
  for project-owner visual review.
- Compact initial-window correction -> the screenshot comparison showed that
  the dominant remaining size difference was the compositor forcing every new
  floating window to a percentage of the usable Workspace. New windows now use
  a bounded 912x600 logical-pixel target: it matches the former 75-percent size
  at 1280x800, does not grow on larger logical outputs, and clamps to a fixed
  32-pixel margin on smaller outputs. The 64-pixel rail remains unchanged. The
  controlled Ptyxis terminal reports an actual 124x32 grid, exceeding the
  required 80x24 minimum. Forty Rocky compositor tests, strict Clippy, and the
  release build pass; the corrected session is active with `NRestarts=0` for
  project-owner review.

- Gate 5 native theme comparison -> live 1280x800 Rocky QEMU captures were
  iterated against all six accepted architecture references. Applications,
  Files, Search, Settings, Date/Time/Notifications, rail, and Overview now use
  the accepted mineral palette, geometry, typography hierarchy, and component
  states.
- Overview theme implementation -> Cairo renders the accepted summary
  wallpaper and static chrome once into a compositor-owned memory buffer; the
  same two authoritative live Workspace framebuffers are then sampled in full
  through the shared `overview_viewports` transform. No reconstructed preview,
  second input path, or dependency patch was introduced.
- Local Gate 5 checks -> eight `outpost-core` tests, shell build/tests, strict
  shell Clippy, formatting, and `git diff --check` pass.
- Rocky Gate 5 compositor checks -> 19 compositor tests pass after the rail
  width regression expectation was derived from the shared token.
- Refined Overview chrome -> the Rocky release build is active in QEMU with the
  accepted gold-seam background geometry, equal strong yellow borders and broad
  glow behind both panes, and integrated close controls. All 19 compositor
  tests and strict Clippy pass, and a fresh framebuffer capture verifies both
  complete live Workspace views remain intact.

- Legacy inventory: 35 gate manifests reviewed and mapped into twelve new gates.
- Asset inventory: seven basic Workspace/Overview mockups and two runtime
  backgrounds moved; settings/dialog/modal/launcher references excluded.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`.
- `git diff --check` -> passed with no output.
- HDAE discovery links resolve to the repository-local managed skill copies.
- Repository inventory -> 35 legacy gate manifests and 12 new manifests.
- Historical commit subjects below retain the former working name as exact
  repository evidence.
- Foundation commit -> `a7bc1ee` (`Establish clean New Desktop foundation`).
- Initial checkpoint commit -> `0c0993f` (`Record New Desktop foundation checkpoint`).
- Architecture/gate refinement commit -> `2a1ac6b` (`Refine New Desktop architecture and gates`).
- The complete project tree moved from the temporary `new-desktop/` directory
  into the standalone Outpost repository; the temporary directory was removed.
- Standalone repository baseline commit -> `abc993f` (`Establish standalone
  Outpost foundation`).
- Initial standalone commits `abc993f` and `3530a64` were pushed to `main`.
- Gate 1 accepted by the project owner after review of the foundation and gate
  map.
- Gate 2 and Gate 3 batch, dedicated-branch strategy, and separate human
  checkpoints approved by the project owner on 2026-12-07.
- Gate 2 experience contract, deterministic tiling model, shared token source,
  native GTK 4 prototype, and eight canonical references implemented on
  `hdae/2-experience-design-system`.
- `./tests/check-experience.sh` -> all six model tests, audits, native GTK build,
  Clippy, and byte-for-byte reference regeneration passed.
- Native prototype launch -> application remained running on macOS with GTK
  4.24.2 until stopped after verification.
- `make qemu-test` -> clean Gate 2 build and verification in an ephemeral Rocky
  Linux 10 AArch64 guest; GDM started an auto-login Wayland session and the GTK
  prototype remained running. GNOME/Mutter hosted this prototype and was not
  represented as the Outpost compositor.
- Gate 2 accepted by the project owner on 2026-12-07 with direction to replace
  the hosted GNOME session with the direct Outpost Wayland session in Gate 3.
- Gate 3 dependency/protocol/renderer/direct-session decisions are recorded in
  `docs/GATE-3-ARCHITECTURE.md`; released Smithay 0.7.0 and gtk-rs 0.11.5 are
  pinned without patches, forks, or Git dependencies.
- `./tests/check-architecture.sh` -> six scene/scheduler tests and strict Clippy
  pass; dependency override and Git-source audits pass.
- `make qemu-test` -> fresh Rocky Linux 10.3 AArch64 build passes and starts the
  unprivileged Outpost Smithay process directly on `tty1` with its own DRM
  framebuffer and `wayland-1` socket. GDM is inactive; GDM and GNOME Shell are
  not installed; no GNOME Shell or Mutter process is running.
- Direct real-client probe -> Smithay's Pixman renderer imports committed XDG
  surface buffers into the Outpost-owned DRM framebuffer; libinput pointer and
  keyboard events use the same full-output geometry; controlled Ptyxis and its
  agent remained active under the direct session.
- Fresh `make qemu-test` after the real-client change -> rebuilt the Rocky base
  inputs, used a new ephemeral overlay, passed Gate 1-3 tests and strict Linux
  Clippy, and required the direct service, Wayland socket, and controlled
  Ptyxis process before reporting readiness.
- Real-client composition milestone commit -> `1b0834e`.
- Two-Workspace runtime probe -> Ptyxis and Firefox stayed active; the
  compositor registered two XDG surfaces, rendered them into two independent
  authoritative `MemoryRenderBuffer` framebuffers, sampled those same buffers
  side by side in Overview, and emitted the harness-checked exact readiness
  state `2 live Workspace framebuffers`.
- Latest clean `make qemu-test` -> a fresh ephemeral overlay passed every Gate
  1-3 regression and strict Linux Clippy before reaching that two-live-
  Workspace readiness state.
- Two-Workspace Overview milestone commit -> `87e49fa`.
- Shared Overview transform probe -> rendering and pointer targeting now use
  the same card rectangles; pointer coordinates are inverse-scaled into the
  selected Workspace surface. The exact midpoint/outside-card test and a fresh
  Rocky QEMU run passed.
- Shared Overview transform milestone commit -> `3cc3a63`.
- Controlled live-workload probe -> Ptyxis and Firefox independently update
  terminal/browser content every 250 ms. F1 selects Overview; F2/F3 select a
  full-size Workspace. The compositor uses one `workspace_views` layout for
  both rendering and inverse input, and Work/Overview reference the same
  `MemoryRenderBuffer` index.
- Fresh `make qemu-test` -> exit 0 after normal shutdown of a new ephemeral
  Rocky Linux 10.3 AArch64 overlay. Gate 1-3 tests, strict Linux Clippy, and all
  three compositor tests passed. The fixed two-second runtime probe verified
  advancing total commits, each Workspace's commits and renders, output frames,
  and frame callbacks while Overview remained visible.
- Changing live Workspace milestone commit -> `8c3ad1f`.
- Full default Gate 3 performance run -> five active minutes passed at 15.53%
  of one vCPU, 56,832 KiB RSS with zero growth, 49.06 context switches/s,
  60.26 frames/s, 13,282 us maximum render time, and 1,438 us maximum
  input-to-present time. Five idle minutes passed at 0.01% CPU, zero RSS
  growth, 1.21 context switches/s, and exact zero commit, render, output-frame,
  or callback changes. Raw evidence is retained in the Gate 3 bundle.
- Forced session recovery -> systemd replaced killed compositor PID 6102 with
  PID 7615; both changing clients, native F1/F2/F3 switching, and advancing
  counters passed again on the recovered direct session.
- Performance and recovery milestone commit -> `d72043d`.
- Gate 3 technical-passage checkpoint commit -> `4189197`.
- Gate 3 accepted by the project owner on 2026-12-08 after review of the live
  Rocky QEMU demonstration.
- Gate 2 PR #1 and Gate 3 PR #2 verified merged into `main`; Gate 4 scope,
  dedicated branch, planned commits, evidence, and human demonstration stop
  were approved by the project owner on 2026-12-08.
- Gate 4 production boundary documented; dependency-free `outpost-core` now
  owns Workspace/window state, persistent tiling, floating stacks, focus,
  scene order and hit testing, shared Work/Overview views, and damage
  scheduling.
- `./tests/check-runtime.sh` -> eight deterministic runtime contract tests and
  strict Clippy pass; dependency audits pass.
- Gate 1-3 regression checks all pass after the production core addition.
- Production Smithay now consumes `outpost-core` as the single Workspace,
  layout, scene, hit-test, focus, live framebuffer, and scheduling owner.
- Native GTK 4 rails and empty states, typed shell controls, popup placement
  and grabs, modal scrims, floating move/resize, live tiled swapping, exact
  final-close lifecycle, and direct-session recovery are implemented.
- Full default Gate 4 `make qemu-test` -> five active minutes pass at 16.03% of
  one vCPU, 64,548 KiB RSS with zero growth, 48.03 context switches/s, 59.54
  frames/s, 12,957 us maximum render time, and 2,867 us maximum
  input-to-present latency. Five idle minutes pass at 0.02% CPU, zero RSS
  growth, 0.99 context switches/s, and exact zero commit, Workspace-frame,
  output-frame, or callback changes.
- Controlled final close reveals both native GTK Workspace empty states;
  systemd recovery replaces PID 7440 with PID 11552 and restores both changing
  clients and live Overview counters.
- A later project-owner `make qemu-test` failed the accepted active CPU budget
  at 48.32%. The failure reproduced locally; the harness now retains failed
  snapshots, installs locked release binaries, records output dimensions and
  phase timing, and renders only exact authoritative scene/output damage.
- The complete 30-second matrix passes at 11.23% active CPU and 0.00% idle CPU,
  including final close and forced recovery. Three fresh five-minute optimized
  runs remain inconsistent: 28.71%, 32.19%, and 37.84% active CPU. The first
  two pass CPU but fail the strict 33,333 us maximum render criterion; phase
  timing shows independent Workspace and output stalls. The third also fails
  CPU. A macOS foreground-scheduling experiment did not help and was removed.
- The project owner approved a QEMU-only bounded-outlier criterion while
  retaining CPU as the primary constraint: active CPU remains capped at 35% of
  one vCPU, at least 99.9% of active frames must complete within 33,333 us, and
  no render may exceed 100,000 us. Existing memory, idle, input-latency, and
  wakeup limits remain unchanged; forced redraws or higher CPU use are not an
  acceptable way to meet frame timing.
- The QEMU entry points are separated: `make qemu-test` builds and opens the
  current live Outpost desktop for human review without prior-gate suites or
  long soaks; `make qemu-verify` runs the complete regression, performance,
  final-close, and recovery matrix.
- `./tests/check-qemu-harness.sh` passes with the command split and approved
  performance rule enforced.
- Fresh `make qemu-test` -> reused the prepared Rocky base, created a new
  ephemeral overlay, skipped all prior-gate suites and long automated probes,
  built the current release compositor and shell, and reached the live direct
  Outpost Overview. The QEMU desktop remains open for project-owner review.
- The first modifier fallback passed injected QEMU input but failed the project
  owner's physical Mac review because Control-number and Shift-number input
  conflicted with host behavior.
- Physical Mac review exposed that synthetic input and internal frame metrics
  were insufficient evidence: QEMU still displayed the boot splash, and
  `Control+Option+2` switched to QEMU's `parallel0` console. The correction
  replaces single-buffer redraw with vblank-synchronized double-buffer page
  flips and replaces QEMU-reserved shortcuts with `Control+Shift+O/J/K`.
- A fresh framebuffer capture now shows two complete live Workspace renditions
  in Overview. Injected `Control+Shift+J`, `Control+Shift+K`, and
  `Control+Shift+O` reached Workspace 1, Workspace 2, and Overview. The VM is
  open for project-owner motion/flicker and physical-keyboard confirmation.
- Project-owner restart review still reported flicker during live updates.
  Twelve consecutive QEMU framebuffer captures showed expected terminal and
  browser changes without stale or blank scanout frames, which isolated the
  remaining visible blank transition to the demonstration terminal issuing
  `clear` before every 250 ms update. The terminal now clears once at startup
  and updates in place. Eight Rocky compositor tests pass, including a
  regression that prohibits destructive per-frame clearing; the corrected VM
  is open for renewed motion review. The project owner confirmed the live
  Overview no longer flickers after this correction.
- Project-owner review then found that pointer motion and clicks worked without
  any visible mouse cursor. The compositor's cursor-image callback had been a
  no-op and the direct output contained no cursor element. The direct renderer
  now composites a default software cursor or a client-provided cursor surface
  above the authoritative output, damages only bounded old/new cursor regions,
  and starts the pointer at output center. Ten Rocky compositor tests pass,
  including visible/transparent cursor pixels and output-clipped cursor damage;
  the release build is active in the open VM without service errors and awaits
  project-owner visual confirmation.
- Project-owner visual review exposed persistent cursor trails across the
  uncovered Overview background. Cursor damage redrew live Workspace elements
  but only restored the output background during a full redraw, leaving each
  old cursor image behind outside the cards. Every bounded output-damage region
  now restores the background before compositing the same live elements; this
  does not force full-output redraws. Ten Rocky compositor tests and strict
  Clippy pass, and the corrected release is active on Overview for renewed
  visual review.
- Project-owner review then corrected the earlier claim that Overview showed
  complete Workspaces: the cards were cropped. Smithay had been given the
  smaller card size as the destination without an explicit source rectangle,
  so it inferred that same smaller rectangle as the source and sampled only
  the Workspace's top-left. Overview now explicitly samples the complete
  1280x800 Workspace framebuffer into each smaller 16:10 card. Eleven Rocky
  compositor tests and strict Clippy pass, including a regression that requires
  the Overview source to remain the complete Workspace; the release is active
  on Overview for project-owner review.
- Project-owner physical-keyboard review found `Control+Shift+O/J/K` still did
  not navigate. The compositor compared evdev event codes with XKB codes that
  are offset by eight; synthetic checks had used the wrong XKB-number inputs
  and therefore masked the defect. Navigation now resolves layout-aware raw
  Latin XKB key symbols and preserves optional F1/F2/F3 handling. Eleven Rocky
  compositor tests and strict Clippy pass, and the corrected release is active
  on Overview for renewed physical Mac/QEMU confirmation.
- Project-owner physical-keyboard review confirmed navigation works and set the
  final interaction: `Control+Shift+Space` opens Overview from anywhere;
  Overview-scoped `Control+1` through `Control+9` then `Control+Q` through
  `Control+P` select Workspaces 1 through 19 when present. Injected Rocky QEMU
  smoke reached Overview and Workspace 2 through the new bindings; physical
  confirmation of these exact replacement bindings remains pending.
- Project-owner review confirmed floating move/resize works and identified the
  actual remaining defect: tiled clients looked floating because their visible
  content was inset and off-center. Outpost positioned each outer Wayland
  surface at the tile origin without compensating for the client's declared
  XDG window-geometry offset. Rendering and pointer targeting now position the
  declared window geometry at the authoritative tile. A fresh framebuffer
  capture shows Ptyxis filling the complete 1208x800 work area beside the
  72-pixel rail. The rail's always-visible `T/C` behavior control now opens a
  native popover and visibly reports Tiled/Floating and Click/Pointer state.
  Twelve Rocky compositor tests and strict compositor/shell Clippy pass; the
  corrected release is active for project-owner review.
- Project-owner review then found that pressing the `T/C` control crashed and
  restarted the desktop. Five journaled failures traced to an invalid XDG
  popup-grab root: the compositor supplied the popup instead of its owning
  top-level rail surface. The implementation now uses Smithay's released
  `find_popup_root_surface` API without patching dependencies. Twelve Rocky
  compositor tests, strict Clippy, and a release build pass; repeated pointer
  activation leaves the deployed service active with `NRestarts=0`. Human
  confirmation of the visible popover and its choices remains pending.
- Project-owner follow-up found that the stable control still did not toggle
  Tiled/Floating. Direct shell IPC proved the compositor transition worked.
  Runtime geometry then showed a mapped `149x310` popup with a committed buffer
  hidden by incorrect renderer ordering: Outpost passed its bottom-to-top scene
  to Smithay's front-to-back occlusion API. Rendering now reverses the same
  authoritative scene order used by hit testing, and popup grabs follow the
  released Smithay focus/validation pattern. Thirteen Rocky compositor tests
  and strict Clippy pass. An end-to-end pointer journey visibly opened the
  popover, selected Floating and Tiled, changed the rail label and client
  geometry, and reported each authoritative layout with `NRestarts=0`.
- Project-owner review then found intermittent browser content to the right of
  the floating window after toggling from tiled to floating and switching
  Workspaces with the behavior popover open. The compositor was rendering the
  client's previously committed tiled-size buffer without clipping it to the
  new authoritative floating rectangle. Every Wayland surface-tree render
  element is now cropped to its scene geometry through Smithay's released
  `CropRenderElement`; no dependency is patched and no second geometry path is
  introduced. Fourteen Rocky compositor tests and strict Clippy pass. The
  deployed release repeated tiled-to-floating plus multiple Workspace switches
  while the popover remained mapped; a framebuffer capture shows no content
  outside the floating rectangle and the service reports `NRestarts=0`.
- Project-owner review then found that detaching Firefox's active tab on
  Workspace 2 moved the new window into Workspace 1. New unparented toplevels
  had used a least-populated-Workspace bootstrap rule with no application
  affinity. The compositor now persists each application Wayland client's
  Workspace until disconnect and gives that affinity precedence for every
  later toplevel. Fifteen Rocky compositor tests and strict Clippy pass. A
  controlled real Firefox tab drag created a third client window; Overview
  showed Ptyxis alone in Workspace 1 and both Firefox windows tiled in
  Workspace 2 with `NRestarts=0`. This is a Gate 4 placement invariant, not a
  claim that Gate 6 process/container isolation is already implemented.
- Project-owner review then found that closing one of two tiled Firefox windows
  left the survivor at half width. The core model had already collapsed the
  layout, but the compositor did not reconfigure the surviving XDG toplevel.
  Normal destruction, explicit client cleanup, and dead-client pruning now
  reconfigure every affected Workspace after removal. The deterministic
  sibling-collapse contract, fifteen Rocky compositor tests, and strict Clippy
  pass. A real two-window QEMU close immediately expanded the survivor to the
  complete 1208x800 work area beside the rail with `NRestarts=0`.
- Project-owner visual review then found a changing yellow border around the
  last-clicked rail button and a lightning-like fallback cursor in Overview.
  The border was the shell's explicit GTK focus outline, while the cursor came
  from two overlapping procedural masks. Rail buttons now suppress border,
  outline, and shadow styling in every state without losing selected fills;
  the fallback cursor is one conventional arrow glyph. Sixteen Rocky
  compositor tests, two token tests, strict compositor/shell Clippy, both
  release builds, runtime and QEMU harness checks pass. A real Workspace 2 ->
  OV click journey produced an Overview capture with no focused-button outline
  and a conventional arrow; the session remains active with `NRestarts=0`.
- Project-owner review then found the terminal's text cursor appearing over its
  live Overview card. Overview now always renders the Outpost arrow, while
  full-size Workspaces continue honoring client cursors and hiding. Seventeen
  Rocky compositor tests and strict Clippy pass; a real terminal-card hover
  shows the arrow with the service active and `NRestarts=0`.
- The reported thumbnail pixelation is not nearest-neighbor rendering: released
  Smithay 0.7/Pixman already uses bilinear filtering. Better minification would
  require an area/mipmap filter the released API does not expose, a software
  intermediate, or higher-resolution client rendering. Those alternatives add
  CPU/memory cost and were not silently introduced under the CPU-primary rule;
  no dependency patch or prohibited duplicate preview path was added.
- The project owner chose to retain bilinear Overview filtering for now;
  higher-quality thumbnail minification is not remaining Gate 4 work.
- Gate 5 Overview input now owns secondary clicks: right-clicking a live
  Workspace opens an Outpost context menu instead of forwarding the click to
  its application. The menu exposes implemented open, tiled, and floating
  actions; the title is centered and close controls are more visible. Twenty
  Rocky compositor tests and strict Clippy pass; commit `a3ffd51` is deployed.
- Project-owner review then found scrolling absent in the browser and likely
  every client. The compositor had no `PointerAxis` branch, so libinput wheel
  and touchpad frames were discarded. Axis routing now preserves smooth
  values, wheel `v120` steps, natural direction, and touchpad stop frames while
  Overview retains input from its live previews. Twenty-one Rocky compositor
  tests, strict Clippy, and the optimized AArch64 build pass; commit `150c1e2`
  is deployed with the service active and `NRestarts=0`.
- Project-owner direction then made the Overview glow and close control
  hover-only and required confirmation before deleting a Workspace containing
  applications. The compositor now uses the shared Overview card geometry for
  hover, rendering, and close hit testing; empty Workspaces delete immediately,
  application-bearing Workspaces show a blocking confirmation, the final
  Workspace is protected, and the remaining live view reflows. Twenty-five
  Rocky compositor tests, strict Clippy, and the optimized ARM64 build pass;
  the restored QEMU review session is active with `NRestarts=0`.
- Project-owner direction then made the bright Workspace perimeter hover-owned
  and requested mineral dark GTK windows and borders. The shared token crate
  now generates the supported GTK 3/4 theme used by every Outpost launch path;
  first-party GTK explicitly prefers dark mode. Five token tests and 26 Rocky
  compositor tests pass, strict shell/compositor Clippy and optimized ARM64
  builds pass, a direct GTK launch emits no theme lookup or CSS parser warning,
  and the deployed review session is active with `NRestarts=0`.
- Project-owner review clarified that dark/light is an application appearance
  setting rather than terminal content styling and required thin real-window
  borders. Outpost now publishes desktop `color-scheme='prefer-dark'`, supplies
  Ptyxis its supported `interface-style='dark'` preference, and draws a
  one-pixel mineral edge inside every client window's authoritative scene
  rectangle. Twenty-seven Rocky compositor tests and strict Clippy pass; the
  optimized ARM64 build is deployed, the live terminal canvas is dark without
  escape-code styling, and the service is active with `NRestarts=0`.
- Gate 5 Settings now exposes real Dark/Light, Tiled/Floating, and
  Click/Pointer controls. Twenty-nine Rocky compositor tests, one shell
  protocol test, strict compositor/shell Clippy, and optimized builds pass.
  The live Rocky matrix changed every choice, verified the standard desktop
  and Ptyxis appearance values, persisted all choices across a session restart,
  and restored the review VM to dark, tiled, click focus with `NRestarts=0`.
- The project owner refined Overview once more: every idle Workspace now keeps
  a thin subdued yellow perimeter, while only the hovered Workspace receives
  the bright yellow edge, broad gold glow, and close control. Twenty-nine Rocky
  compositor tests, strict Clippy, and the optimized ARM64 build pass; a fresh
  live capture confirms the idle state and the service remains at
  `NRestarts=0`.
- The canonical Overview wallpaper now uses softer mineral-fold transitions
  and sparse low-contrast center extensions while preserving its accepted
  palette and gold seams. Twenty-nine Rocky compositor tests and strict Clippy
  pass; the optimized ARM64 build is deployed, a fresh 1280x800 framebuffer
  capture confirms readable live views over the quieter texture, and the
  service remains active with `NRestarts=0`.
- Project-owner browser review found delayed scrolling followed by an
  over-fast burst and required scrolling speed to be configurable. Outpost now
  emits one immediate continuous axis stream instead of exposing both raw and
  accumulating detent streams, applies a conservative Standard rate, and
  persists Slow/Standard/Fast in Settings. Twenty-nine compositor tests, one
  shell protocol test, both strict Clippy runs, and both optimized ARM64 builds
  pass. Slow and Standard changed through the live protocol, Standard survived
  a session restart, and the service remains active with `NRestarts=0`.
- Gate 5 workflow corrections now dismiss Applications and Files panels after
  a successful launch request, provide compositor-owned floating resize zones,
  and publish live dark/light appearance through the standard user settings
  bus. Thirty compositor tests, six token tests, two shell tests, strict Clippy,
  and optimized ARM64 builds pass. A live Dark to Light to Dark matrix changed
  the GTK theme, desktop color scheme, Ptyxis preference, and shell palette
  without restarting Outpost; `NRestarts=0` throughout.
- Project-owner review found the reduced hover treatment too weak and visibly
  layered, the Overview frame too far from its live Workspace, and the GTK
  panel shadow boxy in Light mode. The hover now uses a 24-pixel quadratic
  opacity falloff, the shared render/hit-test frame uses an even 8-pixel inset,
  and shell panels retain their rounded mineral border without a drop shadow.
  Thirty Rocky compositor tests, seven token tests, strict Clippy, and both
  optimized ARM64 builds pass; the deployed review service remains active with
  `NRestarts=0`.
- Workspace presentation now includes the accepted mineral background in the
  compositor-owned authoritative scene instead of a flat clear color. Workspace
  1 uses the reference crop and Workspace 2 uses a subtle 4.5% centered crop so
  their backgrounds are related but not identical. Rail panels now sit directly
  beside the rail with a themed pointer centered on the invoking control, and
  fresh or invalid layout preferences default to Floating. Thirty-one
  compositor tests, nine core tests, eight token tests, three shell tests, all
  strict Clippy checks, and both optimized ARM64 builds pass; the live VM is in
  Floating mode with `NRestarts=0`.
- Project-owner review showed that both native GTK rail-pointer corrections
  failed: explicit pointing rectangles assigned before attachment and then
  after attachment/on map still left every constrained panel pointing at its
  own midpoint. Outpost no longer delegates that visual relationship to GTK.
  One shared panel wrapper disables the native arrow and draws a mineral pointer
  for Applications, Files, Search, Settings, Audio, Wi-Fi, Battery, and
  Date/Time. Project-owner review exposed that the first owned-pointer
  implementation attempted a direct conversion between separate GTK native
  surfaces; it failed and left every pointer at the top-edge fallback. The
  next shell-side calculation still failed because the compositor rendered the
  popup at a clamped output position while reporting GTK's original off-screen
  position in `xdg_popup.configure`. The final bounded attempt now reports the
  same constrained parent-relative geometry that Outpost renders. Thirty-three
  Rocky compositor tests, including two coordinate regressions, and strict
  Clippy pass; the optimized compositor is deployed with `NRestarts=0`. Final
  visible alignment was confirmed correct by the project owner on 2026-12-08;
  the pointer remains part of the accepted rail-panel design.
- Project-owner review then found browser scrolling completely inactive. The
  tuned path treated QEMU's zero continuous wheel amount as authoritative and
  discarded its valid `v120` detent, while also omitting standard wheel-step
  metadata. Outpost now falls back to the nonzero detent and sends the scaled
  continuous value and scaled `v120` metadata together in one Wayland frame.
  first correction restored scrolling but exposed that applications could use
  unscaled wheel-step metadata and that QEMU's nonzero raw amount could be much
  larger than one detent, bypassing the selected speed. The current path
  normalizes a wheel event from `v120` when available and emits only one scaled
  continuous stream. Slow, Standard, and Fast now produce 6.75, 10.5, and 15
  units per detent. Thirty-three Rocky compositor tests and strict Clippy pass;
  the optimized build is deployed with `scroll-speed=slow` and `NRestarts=0`.
  Physical browser feel and immediate speed changes remain a project-owner
  demonstration checkpoint.
- Floating-window resize zones now display compositor-owned horizontal,
  vertical, and diagonal resize cursors selected from the same authoritative
  edge/corner hit test used to begin resizing. The cursor remains centered on
  the draggable boundary and application cursors resume away from it. Thirty-five
  Rocky compositor tests and strict Clippy pass; the optimized build is
  deployed with `NRestarts=0` and awaits project-owner visual confirmation.
- The Workspace rail is now 64 pixels wide while retaining 44-pixel control
  targets. Eight embedded, symbolic thin-stroke SVGs replace the heavier stock
  rail glyphs, render at 24 pixels, and follow the live Dark/Light palette.
  Shared GTK header bars now use a compact 28-pixel baseline with 22-pixel
  controls, while Firefox receives its supported compact-density preference
  because its two-row browser chrome is not governed by GTK header-bar sizing.
  Date and time use separate typographic levels inside a compact mineral card
  with distinct top and bottom border tones for depth. Nine token tests, four
  shell tests, all 36 compositor tests, every affected strict Clippy check, and
  both optimized ARM64 builds pass. The release builds are deployed with
  `NRestarts=0` and no
  resource, icon, or CSS warning in the session journal; final visual judgment
  remains the project-owner checkpoint.
- Ptyxis's bundled libadwaita `AdwHeaderBar.main-header-bar` did not inherit the
  generic theme's compact dimensions. Outpost now installs a user-priority GTK
  4 override scoped only to `window.ptyxis-window` that reduces its header,
  title, and controls without changing the accepted rail or Firefox chrome.
  Ten shared-token tests, all 36 compositor tests, strict compositor Clippy,
  and the optimized ARM64 build pass. The build is deployed with
  `NRestarts=0`; the session journal reports no GTK or CSS parser warning, and
  final terminal-header height remains a project-owner visual checkpoint.
- The project owner accepted the compact terminal header and directed the same
  size across supported headers plus floating maximize and edge snapping.
  Outpost now applies a shared 40-pixel header target with 28-pixel controls,
  raised from 30 pixels when that increase was not visually distinguishable in
  project-owner review and enforced at user priority for GTK 4, publishes
  minimize/maximize/close controls, honors XDG maximize/unmaximize requests,
  preserves normal floating geometry for restore, and snaps top-center to the
  full Workspace work area or the left/right edge to exact halves. Tiled mode
  is unchanged. Ten core tests, ten token tests, all 37 compositor tests,
  strict Clippy for every affected crate, and the optimized ARM64 compositor
  build pass. The implementation is live with `NRestarts=0` and no GTK/CSS
  warning; physical drag and button interaction remain the human checkpoint.
- Gate 5 primary workflows are now live. Applications filters by category and
  query and routes every card to an installed application or native Outpost
  surface; Files supports location, result selection, query filtering, and a
  real Nautilus launch; Search filters and activates application, file, and
  Settings results; every Settings category is navigable. The versioned shell
  socket now acknowledges success and returns bounded failure text that remains
  visible in the invoking panel. Nautilus, GNOME Text Editor, and GNOME Software
  are versioned QEMU base dependencies. Eight shell tests and all 37 compositor
  tests pass with strict Clippy and optimized ARM64 builds; live launch probing
  registered all three applications as Workspace-owned windows with no pending
  surfaces and `NRestarts=0`. Project-owner interaction review is pending.
- Repeated Browser launch initially failed because the existing controlled
  Firefox instance used a locked Workspace profile while the launcher requested
  another `--no-remote` instance and supplied no named display for Firefox's
  remote helper. The launcher now publishes the active Outpost display name and
  requests a new window from that Workspace profile. All 37 compositor tests
  and strict Clippy pass; a live action increased client windows from two to
  three with no pending surface or service restart.
- GNOME Text Editor remained light even though the desktop published
  `color-scheme='prefer-dark'` and the editor used `style-variant='follow'`.
  The GTK portal backend lacked an Outpost display in the user-manager
  environment, failed to start, and left the standard appearance portal without
  a color-scheme value. Outpost now updates Text Editor's supported
  `style-variant` directly with the session Dark/Light setting. All 37 Rocky
  compositor tests, strict Clippy, and the optimized ARM64 build pass. The live
  acknowledged Dark -> Light -> Dark sequence changed both values together;
  the editor remained registered with zero pending surfaces and `NRestarts=0`.
- Overview Workspace frames now use sharp corners with no inset between the
  border and authoritative live view. Desktop zoom follows logical output
  scaling in 25-percent steps from 100 through 250, publishes fractional scale
  and viewporter support to clients, derives a readable default from physical
  resolution, persists manual selection, and recalculates with a compositor
  notice when a new output signature is found at session startup.
- The Workspace rail now has one event-driven item per running WindowId. Two
  Firefox windows published as two distinct entries and exact-window activation
  succeeds. The former hover crop was removed after live review showed that a
  final-scene framebuffer crop includes occluding windows; Outpost does not add
  a screenshot cache or parallel per-window render path.
- Fresh validation -> eleven core tests, ten shell tests, and all 39 Rocky
  compositor tests pass; strict shell and Rocky compositor Clippy pass; release
  ARM64 compositor and shell builds pass. The Settings slider now snaps to the
  seven supported steps and both Workspace shells synchronize changes from the
  persisted preference without polling. The live direct session exercised all
  seven steps from 100 through 250 percent at their expected logical sizes,
  kept both rails alive with `NRestarts=0`, preserved a manual 175-percent
  choice across session restart, and returned to 100 percent for review.
- Focus indication now uses the existing compositor-owned one-pixel window
  edge: the actual keyboard-focused client is muted mineral gold and all other
  clients remain gray. Ten token tests, all 39 Rocky compositor tests, and
  strict token/compositor Clippy pass. Two live Firefox windows exchanged the
  gold edge under exact activation in Click mode and real libinput pointer
  motion in Pointer mode; the review desktop is restored to Click mode with
  `NRestarts=0`.
- The Gate 5 regression pass corrected five live issues together. The Rocky
  base now verifies GNOME Text Editor and every other declared representative
  application at provision time; a real Applications-card action opens the
  editor. Rail popovers are non-modal and coordinated, so one click replaces
  Settings with Applications. Misleading occluded window-hover crops and their
  protocol were removed. Wheel frames now carry both scaled continuous and
  scaled `v120` semantics; a real uinput/libinput/Smithay sequence moved Ptyxis
  scrollback from lines 96-120 to 78-103. The shell keeps one fixed GTK geometry
  base while Dark/Light changes only the palette, and the compositor forces a
  complete damage/configure pass on appearance changes. Live Dark and Light
  Settings captures have identical 891x539 bounds with no white backing or
  stale-border artifacts. Eleven token, ten shell, and 39 compositor tests pass
  on Rocky Linux; the release remains active with `NRestarts=0`.
- Gate 5 scrolling is now materially slower and directly measurable. The same
  eight-detent Ptyxis workload moves approximately 4 lines on Slow, 8 on
  Standard, and 14 on Fast instead of the former Standard's approximately 18.
  Natural Scrolling is persisted, enabled by default, exposed in Settings, and
  applied live through libinput; toggling it reverses the same controlled
  gesture. Thirty-nine compositor tests, ten shell tests, both strict Clippy
  runs, and both optimized ARM64 builds pass. Standard plus Natural survived a
  full service restart and the live session remains at `NRestarts=0`.
- Rail-launched panels now share one interaction contract. Applications and
  every compact status panel have the same close control as Settings; the four
  primary workflow panels use the same base geometry and native GTK transition.
  Outside clicks are dismissed by the compositor's authoritative scene hit
  test while popovers remain non-modal, preserving single-click switching
  between rail controls. Ten shell tests, all 39 compositor tests, both strict
  Clippy runs, and both optimized ARM64 builds pass. A controlled live sequence
  proved open, outside-dismiss, one-click Applications-to-Settings replacement,
  and explicit close with `NRestarts=0`; Applications is open for review.
- Window minimization is now owned by the compositor rather than treated as a
  close or hidden client-side state. A minimized window leaves the authoritative
  Workspace scene while retaining its floating geometry, tiled-tree slot, and
  exact per-window rail identity; the rail item becomes visibly muted and
  restores, raises, and focuses that window. Fourteen core, ten shell, twelve
  token, and all 39 Rocky compositor tests pass with strict compositor/shell
  Clippy and optimized ARM64 builds. A live Ptyxis minimize changed the v2 rail
  record to `minimized`, revealed the empty Workspace state, and stopped all
  Workspace/output frame advances for a measured three-second interval. Its
  muted rail item restored the same 912x600 window at 200,136 with the gold
  keyboard-focus edge and `NRestarts=0`.
- The empty Workspace no longer contains launch cards, a heading, or guidance
  copy. Ten shell tests and strict Clippy pass locally and in Rocky, the
  optimized ARM64 shell is deployed, and a live capture with the terminal
  minimized shows only the mineral background and rail with its muted window
  item retained and `NRestarts=0`.
- Every rail-launched panel now follows one Settings-derived interaction and
  geometry contract: a fixed 855x592 live footprint, no redundant close
  control, and a 200-millisecond crossfade on map, coordinated dismissal, and
  Applications category changes. Eleven shell tests and twelve token tests pass
  locally and on Rocky with strict Clippy. Live Applications, Work-category,
  and Settings captures retain identical bounds, and the deployed release is
  active with `NRestarts=0`.
- Project-owner direction adds deterministic new-window behavior to Gate 5:
  every newly mapped window must be raised and receive keyboard focus, with
  Pointer focus resuming on the next pointer motion over another window.
  Placement is a per-Workspace preference; Efficient is the default and
  minimizes overlap, while Stacked provides a bounded card cascade.
- New-window focus and placement are implemented and live in Rocky QEMU.
  Seventeen core, 39 compositor, and eleven shell tests pass with strict
  Clippy; optimized ARM64 builds pass. Stacked persisted across restart, then
  both Workspaces returned to Efficient. Under Pointer focus, a newly launched
  GNOME Text Editor received actual Smithay keyboard focus as `WindowId 3`;
  the next controlled pointer motion over Ptyxis transferred focus to
  `WindowId 1`. The service remained at `NRestarts=0` and the review desktop is
  ready on Overview.

## Incomplete or unverified

- Exact container mechanism, cross-Workspace sharing behavior, and
  configuration precedence remain decisions for their recorded gates;
  actual-hardware budgets and multi-monitor behavior remain Gate 8 work.
- Gate 5 is technically passed but not accepted. Its final runnable workflow,
  interaction quality, and visual conformance remain the explicit
  project-owner checkpoint.
- A future purpose-built native terminal remains optional. Gate 5 standardizes
  the current terminal and supported GTK applications through the documented
  shared theme without patching upstream packages.
- Runtime DRM hotplug and multi-output topology changes remain Gate 8 scope.
  Gate 5 recalculates zoom when a changed physical output signature is observed
  at session startup; it does not yet promise an in-session hotplug transition.
- Delivery strategy for Gates 6 through 8 before their implementation.

## Required decision and next action

Review the corrected dynamic Overview layout in the shared Rocky QEMU session
and explicitly accept or reject the reopened Gate 5 checkpoint.

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md`
- Reload after context shift: required
- Active gate: Gate 5 reopened; refined dynamic placement deployed, review
  pending
- Open decisions or limitations: actual-hardware budgets remain Gate 8 work;
  replaceable shell experiences remain deferred; no additional Gate 5 static
  mockups are required; Workspace process/container ownership and managed
  override precedence remain Gate 6 work
- Exact next action: project owner reviews the corrected live Overview and
  either reaccepts Gate 5 or identifies a concrete rejection finding

Latest evidence: the final Gate 5 matrix passes 17 core, 16 token, 18 shell,
6 platform, 2 extension-control, and 62 compositor tests. Strict Clippy and
optimized ARM64 builds pass. The live permission, notification, portal,
extension crash/recovery, accessibility, bounded failure, restart, and resource
checks pass in the single shared VM with representative clients intact and
`outpost-session.service` active at `NRestarts=0`.

The final rail refinement is also live in that shared VM. Workflow panels use
the bounded 640-logical-pixel/80-percent height contract with vertical
scrolling, Settings uses the expanded spacing contract, and the rail keeps its
64-pixel width while separating 44-pixel workflow controls from the compact
36-pixel status cluster. Audio, Wi-Fi, Battery, Date/Time, and confirmed
Power/Restart use purpose-built popups with no workflow backdrop. The fixed
rail controls use nine normalized embedded symbolic SVGs. The live 1280x800
capture confirms the centered rail geometry and power control.

Latest evidence: notification toasts now use the compact 304x68 mineral-theme
treatment with token-backed colors, tighter typography and spacing, an
eight-pixel stack gap, and the preserved 28x28 close hit target. All 48 Rocky
compositor tests, strict Clippy, and the optimized AArch64 build pass; the live
VM command completed in 54 ms with `outpost-session.service` active and
`NRestarts=0`.

The shared Settings dropdown no longer expands the page: Application Scale,
Toast Location, and Toast Duration now use anchored GTK popovers, and the test
notification action is a padded secondary mineral button. Fourteen shell tests
and fourteen token tests pass locally and on Rocky with strict Clippy; the
optimized shell is live in the shared VM with two Workspace shells and
`NRestarts=0`. Project-owner visual review of the open-menu geometry remains the
next checkpoint.

Project-owner direction replaced rail-anchored workflow panels with one
centered modal presentation. Applications, Files, Search, Settings, and the
status panels now omit the pointer and open at the exact output center over a
compositor-owned softly blurred, lightly darkened authoritative Workspace
scene. Nested dropdowns remain field-anchored, one rail click still replaces
the current panel, and outside click dismisses the layer. The live shared VM
visibly confirmed Applications, Settings, anchored Application Scale options,
and outside dismissal with two Workspace shells and `NRestarts=0`.
The final low-cost two-pixel softening pass keeps the live panel frame at
9.472 ms with 3.961 ms input-to-present latency in the shared 1280x800 Rocky
VM; no frame exceeded 33 ms in the final capture.

The centered rail-panel backdrop is now darker and carries only a restrained
mineral-amber tint. Both the tint and softening are clipped to the Workspace
work area so the persistent rail remains clear and unchanged.

The branded direct-session splash renderer has been removed. Startup scanout
now shows only the shared dark canvas token until the authoritative Workspace
scene renders, without a second branded or reconstructed scene path. All 52
Rocky compositor tests, strict Clippy, and the optimized AArch64 build pass;
the deployed shared VM reached both Workspace shells with the session active
and `NRestarts=0`.

The Workspace rail now has a one-pixel near-black trailing edge owned by the
compositor. It adds subtle depth without changing the accepted 64-pixel rail,
its controls, modal backdrop clipping, or the rail-free Overview. Fourteen
Rocky token tests, 53 Rocky compositor tests, both strict Clippy checks, and
the optimized AArch64 build pass; the deployed shared VM reached both
Workspace shells with the session active and `NRestarts=0`.

Supported GTK 3/4 window surfaces, decorations, and title bars now use square
outer corners that meet the compositor border exactly; rounded controls,
menus, popovers, and shell panels are unchanged. All 15 shared-token tests and
all 53 compositor tests pass on ARM64 with strict Clippy and an optimized
build. The live dark/light GTK 3/4 theme files carry the square-corner rule,
and the restarted shared VM reached both Workspace shells with the system
service active and `NRestarts=0`.

Rail hover tooltips no longer activate the workflow-panel backdrop. Popup
classification now requires both a rail parent and the fixed workflow-panel
geometry before receiving panel placement or darkening the Workspace; small
tooltips remain anchored to their controls. All 54 compositor tests pass on
ARM64 with strict Clippy and an optimized build, and the deployed shared VM
reached both Workspace shells with the system service active and `NRestarts=0`.

Project-owner direction returns rail-launched workflow panels from the exact
output center to equal eight-pixel insets beside the 64-pixel rail and below
the Workspace top. The shared fixed size, backdrop, crossfade,
outside-click dismissal, and pointer-free treatment remain unchanged. All 15
token tests, 14 shell tests, and 54 compositor tests pass on ARM64 with strict
Clippy and optimized builds. The deployed shared VM reached both Workspace
shells with the system service active and `NRestarts=0`.

The workflow-panel backdrop no longer carries a yellow or amber tint. It now
uses neutral translucent black while preserving the same darkness, softening,
and rail exclusion.

Workflow-panel opening, dismissal, and replacement now use the same quick
200-millisecond crossfade as Settings page transitions. The opening reveal is
deferred until after the first mapped frame so GTK cannot collapse the fade
into the initial presentation. All 14 shell tests pass on ARM64 with strict
Clippy and an optimized build. The deployed shared VM reached both Workspace
shells with the system service active and `NRestarts=0`.

Rail-to-rail modal replacement now preserves the workflow-panel backdrop for
the entire shell crossfade. The compositor no longer treats a direct click on
the persistent rail as an outside-panel dismissal, while clicks in the
Workspace retain normal dismissal behavior. All 55 compositor tests pass on
ARM64 with strict Clippy and an optimized build. The deployed shared VM reached
both Workspace shells with the system service active and `NRestarts=0`.

The compositor no longer draws the redundant `Overview` page heading or
numbered captions beneath the live Workspace views. Their authoritative live
geometry and the footer action treatment are unchanged. All 55 compositor
tests pass on ARM64 with strict Clippy and an optimized build. The deployed
shared VM session is active with `NRestarts=0`.

The clean Gate 5 startup now creates one active, empty Workspace instead of
two. Dynamic Workspace creation and persisted counts remain supported. All 62
compositor tests, strict Clippy, and the optimized AArch64 build pass on Rocky;
the shared VM is deployed with `workspace-count=1`, the session active,
`NRestarts=0`, and no Firefox or Ptyxis demo process.

The current Gate 6 visual refinement preserves integrated client-side title
bars while aligning Firefox's native/XUL window controls with the shared
Outpost GTK control geometry and states. Shared GTK headers are slightly taller
at 36 pixels with 26-pixel controls; Firefox receives the same square control
size, spacing, border, hover, active, and minimize/maximize/close layout through
its managed profile. Firefox's packaged Adwaita-specific circular inner icon
surface is explicitly cleared while its native symbolic icons remain. Seventeen
token, 24 Workspace, and 76 compositor tests pass in Rocky, with strict Clippy
for all three crates. The rebuilt session is active at `NRestarts=0`;
project-owner visual review remains pending.

The Gate 5.1 editor's accepted balanced command shelf now uses a denser row
rhythm, quieter switches, consistent native choice and stepper surfaces, and a
subdued working-directory footer. Its three-column information architecture and
single-row title tabs are unchanged. All 73 editor model tests and six UI tests
pass with strict Clippy, formatting, source audits, and the optimized build;
Rocky visual review remains pending.

Gate 5.1 document-opening commands now enter Insert mode so a newly opened or
created document presents live Markdown immediately. Non-opening Ex commands,
including `:w`, continue to return to Command mode. All 74 editor model tests
and six UI tests pass with strict Clippy, formatting, source audits, and the
optimized build; Rocky interaction review remains pending.

Gate 5.1 rendered tables now forward wheel and trackpad input to the document
scroller while retaining whole-table click-to-edit behavior. All 74 editor model
tests and seven UI tests pass with strict Clippy, formatting, source audits, and
the optimized build; Rocky pointer interaction review remains pending.

Gate 5.1 fenced code now drops its rendered panel background whenever the caret
is anywhere from the opening through closing fence, while keeping derived syntax
coloring available during editing and restoring the complete surface after exit.
All 75 editor model tests and seven UI tests pass with strict Clippy, formatting,
source audits, and the optimized build; Rocky interaction review remains pending.

Gate 5.1 rendered bullet, numbered, and task lists now begin 20 pixels inside
the normal document margin. Each source indentation column now derives an
additional visual margin instead of being collapsed by GTK's paragraph margin,
so nested items step inward without changing source. All 75 editor model tests
and nine UI tests pass with strict Clippy, formatting, source audits, and the
optimized build; Rocky visual review remains pending.

Gate 5.1 lists now follow the same source-authoritative block editing model as
tables and fenced code. Entering any parent or nested item reveals the complete
contiguous list as raw Markdown; crossing a blank line or ordinary paragraph
restores rendered presentation. All 77 editor model tests and nine UI tests pass
with strict Clippy, formatting, source audits, and the optimized build; Rocky
interaction review remains pending.

Gate 5.1 caret-driven presentation updates are now coalesced onto GTK's next
idle cycle. Clicking into or out of a layout-changing Markdown block no longer
removes and reapplies text tags while GTK is still resolving the pointer against
the previous text layout. All 77 editor model tests and nine UI tests pass with
strict Clippy, formatting, the optimized build, and a regression source audit
that rejects synchronous rendering from the cursor-position callback. A
`make qemu-redeploy` attempt stopped before deployment because no retained VM
was reachable on SSH port 2222; no replacement VM was started, and refreshed
Rocky interaction review remains pending.

The retained Rocky VM's terminal log and core PID 76521 identified the remaining
Gate 5.1 heading-click abort: GTK 4.16.7 reported `Byte index 48 is off the end
of the line` while mapping a click through a line whose Markdown marker used the
`invisible` text property. Hidden markers now remain in the Pango byte map under
a transparent, near-zero-width, highest-priority tag. All 77 editor model tests
and nine UI tests pass with strict Clippy, formatting, the optimized build, and
a source audit that prevents reintroducing GTK invisible text. Commit `f2948f9`
was rebuilt and deployed to the retained Rocky VM at 2026-12-12 18:08:45 UTC;
the session and network-broker services are active, and project-owner
heading-click retest is pending.

Gate 5.1 linewise edits now follow Vim semantics: `dd` excludes deletion-only
separator geometry from the register, and repeated `p` leaves the cursor on the
pasted line without accumulating blank lines. Document mode now wraps to a
stable 760-pixel reading column and visually reflows after insertions and
deletions without modifying Markdown source. All 82 editor model tests and 11
UI tests pass with strict Clippy, formatting, source audits, and the optimized
build; Rocky interaction review remains pending.

Gate 5.1 now exposes a persisted `Wrap at` selector beside Line wrapping.
Window uses all available document width by default; 80, 100, and 120 columns
derive their visual width from the active document font and reflow without
changing Markdown source. All 82 editor model tests and 11 UI tests pass with
strict Clippy, formatting, source audits, and the optimized build; Rocky visual
review remains pending.

Gate 6 folder shares now carry separate host-source and Workspace-destination
paths in the sealed version-2 policy. The launcher stages each pinned host
directory in its private Outpost runtime before disposable `/tmp`, `/var/tmp`,
home, shared-memory, and runtime mounts are created, then bind-mounts that staged
directory onto the chosen Workspace destination. The Rocky runtime probe proves
that a read/write host directory mapped directly onto Workspace `/tmp` replaces
the private overlay, exposes its source marker, and persists a Workspace write
to the host source; read-only mappings reject writes, symlink sources fail
closed, and path replacement retains the pinned identity. All 12 Workspace
library tests, 12 Workspace binary tests, the focused compositor creation test,
and strict compositor Clippy pass in Rocky. The rebuilt desktop is deployed to
the retained VM; project-owner creation and interaction review remains pending.

Gate 6 disposable Workspaces now use a private tmpfs root assembled from the
existing host top-level paths before the inherited filesystem is sealed
read-only. This lets explicit share destinations that do not already exist on
the host, including `/tmp2`, be created only inside the Workspace without
modifying the host root. The Rocky namespace and folder-share probes pass with
`/tmp2` as the read-only destination and `/tmp` as the read/write destination;
all 12 Workspace library tests, 12 Workspace binary tests, and strict
all-target Workspace Clippy also pass. The rebuilt desktop is deployed to the
retained VM; project-owner interaction review remains pending.

Live inspection of the project-owner-created Sandboxed Workspace showed that
its sealed version-2 policy contained no `share=` entry: the runtime mount fix
was correct, but the isolation dialog silently discarded a source/destination
mapping left in its text fields when Done was pressed without first pressing
Add folder. Done now validates and commits a complete pending mapping through
the same path as Add folder; an incomplete or invalid mapping keeps the dialog
open instead of silently creating an unshared Workspace. The focused Rocky
compositor regression test and strict all-target Clippy pass, the corrected
desktop is deployed, and both services remain active at `NRestarts=0`.

The isolation dialog now treats the Workspace destination as optional. An
omitted destination maps the canonical host folder to the same absolute path
inside the Workspace; an explicit destination still overrides it. Tab moves
from the host field to the destination and then out of text editing, while
Shift+Tab returns from the destination to the host field. The focused Rocky
compositor test and strict all-target Clippy pass after catching and correcting
an initial focus-transition error; the current desktop is deployed and both
services remain active at `NRestarts=0`.

The share editor now presents Source, optional Destination, and the pending
Read only/Read/write access button on one row, with Add folder centered below.
Each committed mapping owns its own Remove button; changing pending access no
longer mutates a previously added row. The focused Rocky interaction-geometry
test, full preference round trip, strict all-target Clippy, and QEMU harness
contract pass.

Workspace configuration persistence is now proven through a full guest reboot.
The review QEMU path no longer uses `-no-reboot`, so a guest reboot returns
instead of terminating and discarding its ephemeral overlay. A controlled
active Sandboxed Workspace retained its active state, profile, root setting,
network setting, and `/tmp` to `/tmp2` read/write share in the persistent
preference file across reboot. When the test image's graphical target was
started, Outpost recreated the running sealed policy with the identical share
and `/tmp2` existed in its mount namespace. The original review preferences
were restored afterward; both services are active at `NRestarts=0`. Closing a
disposable Workspace still intentionally deletes that Workspace definition and
its shares.

The isolation dialog now presents adding a mapping as a distinct secondary
action: a wider, centered `Add shared folder` control with an amber outlined
surface and a compact plus badge. Its disabled treatment remains visible but
muted until a source is entered, while the filled amber `Done` action retains
the primary visual weight. The focused Rocky interaction test and strict
all-target compositor Clippy pass; the current checkout was rebuilt in a fresh
QEMU review VM and `outpost-session.service` is active at `NRestarts=0`.
The project owner accepted the resulting visual treatment with the complete
Gate 6 demonstration.

The project owner accepted the complete reduced Gate 6 Rocky QEMU
demonstration on 2026-12-12. Profile selection, root behavior, isolated and
normal networking, explicit source/destination folder sharing, clipboard
boundaries, configuration persistence, disposable teardown, and visible
effective-policy behavior were accepted. Gate 6 has no remaining work and is
closed at its required human checkpoint; the exact next action is delivery of
the authorized pull request, followed by separate alignment of Gate 7.
