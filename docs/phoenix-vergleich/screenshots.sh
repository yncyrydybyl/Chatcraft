#!/bin/bash
# Takes the ChatCraft screenshots used in index.html (demo backend, 1400x860).
# Needs xdotool, ImageMagick and an X server on :99, e.g. `Xvfb :99 -screen 0 1400x860x24 &`.
# Run from the repository root after `cargo build --release`.
SS=$(mktemp -d); OUT=$SS/shots; mkdir -p "$OUT"; echo "screenshots go to $OUT"
export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
pkill -f "chatcraft --demo"; sleep 1
mkdir -p "$SS/demohome"
(HOME=$SS/demohome nohup "$PWD/target/release/chatcraft" --demo > "$SS/demo.log" 2>&1 &)
for i in $(seq 1 30); do WID=$(xdotool search --name ChatCraft 2>/dev/null | head -1); [ -n "$WID" ] && break; sleep 1; done
xdotool windowmove $WID 0 0 windowsize $WID 1400 860; sleep 3
shot() { sleep ${2:-1}; import -window root -crop 1400x860+0+0 $OUT/$1.png; }
click() { xdotool mousemove $1 $2 click 1; }
hover() { xdotool mousemove $1 $2; }
focus() { xdotool windowfocus --sync $WID 2>/dev/null; }
type() { focus; xdotool type --delay 15 "$1"; }
key() { focus; xdotool key "$@"; }
nl() { focus; sleep 0.3; xdotool keydown shift; sleep 0.3; xdotool key Return; sleep 0.3; xdotool keyup shift; sleep 0.3; }
esc() { key Escape; sleep 0.4; }
compose() { click 700 816; sleep 0.3; }

click 36 34; shot home-dms 1.5
click 36 100; sleep 1; click 136 235
shot servers-channels-members 2
hover 700 458; shot hover-actions
compose; type "/"; shot slash-commands; key ctrl+a BackSpace
type "@Ju"; shot mention-autocomplete; key ctrl+a BackSpace
# reply to Marlow
hover 700 458; sleep 0.5; click 1104 426; sleep 0.5; type "Ja, im Seitenpanel."; shot reply-composer 0.6; key Return; sleep 1
compose; type "**fett** *kursiv* ~~weg~~ \`code\` ||Spoiler|| :rocket:"; nl; type "\`\`\`rust"; nl
type "fn main() { println!(\"Hallo Matrix\"); }"; nl; type "\`\`\`"; key Return
for n in 1 2 3 4 5 6; do shot typing-$n 0.5; done
shot markdown-reply 2
compose; key Up; shot edit-last 1; esc
click 1138 817; shot emoji-picker 1.2; esc
click 910 24; shot pins 1.2; click 946 24; sleep 0.5
click 1048 24; sleep 0.3; type "thread"; shot search 1.5; key ctrl+a BackSpace; esc; click 946 24; sleep 0.5
key ctrl+k; sleep 0.5; type "eg"; shot quick-switcher 1; esc
click 354 817; shot upload-dialog 1; esc
click 292 24; shot server-menu 1; esc
click 140 822; shot account-switcher 1; esc
click 98 831; shot status 1; esc
click 1150 24; shot help-shortcuts 1; esc
click 294 831; sleep 1; shot settings-account 0.5
click 736 296; shot settings-performance 1.5
click 570 317; sleep 0.6; shot settings-appearance 0.5
click 595 438; shot theme-paper 1; click 519 438; shot theme-midnight 1; click 446 438; sleep 0.5; esc
click 134 371; shot voice-channel 1.5
click 136 235; sleep 1; hover 700 400; for i in 1 2 3 4 5 6 7 8 9 10; do xdotool click 4; sleep 0.1; done; sleep 1; click 450 563; shot thread-panel 2
