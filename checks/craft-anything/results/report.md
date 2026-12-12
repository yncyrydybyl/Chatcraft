# Investigation report

**Question:** How much of a modern community chat client does ChatCraft cover, and does it meet Phoenix-style performance goals?

**Purpose:** Gap list for a clean-room Rust/Matrix rebuild

**Done when:** Every feature on the list is either backed by evidence or listed as a gap.

## What we looked at

- bench-5000.json (text)
- chatcraft (elf)
- rooms.rs (text)
- tests.log (text)
- target/release/chatcraft
- crates/

## What we found

### 28 of 39 expectations are backed by evidence. Gaps: Voice channels: join and talk, Video calls and screen sharing, Device verification, Per-channel notification settings and mute, Desktop notifications, Role and permission editor, Forward a message, Polls, GIF and sticker picker, Link previews, Single sign-on login.

- **Confidence:** Worked it out (derived)
- **Evidence:**
  - `ev_7653fa8fe17daed6f67b1dc6de5e437c9a451653e3e746080af36af1b3e9517f` — "ChatCraft: a native Rust community-chat client on Matrix, measured against a clean-room feature list of a modern community chat client": 28 of 39 expectations satisfied.

## Open questions

_None outstanding._

## How this was done

- **Mode:** Deep (the original's code and files could be read)
- **Engines:** builtin
- **Limitations:**
  - A file being in the folder doesn't prove the app runs it: it may be unused, left over from an update, or there for another reason. Nothing was started, so these are inferences.
  - Crates, versions and source paths come from text left in the file; a path next to other text can pick up a few stray characters, and crates without panics or debug paths leave no trace.
  - No cargo-auditable (.dep-v0) section: the crate list is partial and versions come only from paths.
  - Only names, the ends of some files and the start of the main programs were read. The app's contents weren't unpacked or analysed; next_steps says what to run for that.
  - The file is read as text as it is stored: nothing is run, rendered or formatted, and text a program builds or downloads while it runs isn't here.
  - max_entries (20000) or max_depth (1) stopped the walk, so what's further in wasn't seen. Raise them to see more.
  - nothing matched; the text may be built at run time, encrypted, or come from a resource file (absence is not proof)

