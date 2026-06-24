#!/bin/bash
step=0.05
direction="$1"

vol=$(wpctl get-volume @DEFAULT_AUDIO_SINK@ | awk '{print $2}')

if [ "$direction" = "up" ]; then
    new_vol=$(awk "BEGIN { print $vol + $step }")
    if (( $(awk "BEGIN { print ($new_vol > 1.0) }") )); then
        new_vol=1.0
    fi
else
    new_vol=$(awk "BEGIN { print $vol - $step }")
    if (( $(awk "BEGIN { print ($new_vol < 0) }") )); then
        new_vol=0
    fi
fi

wpctl set-volume @DEFAULT_AUDIO_SINK@ "$new_vol"
wpctl set-mute @DEFAULT_AUDIO_SINK@ 0

volume=$(awk "BEGIN { printf \"%d\", $new_vol * 100 }")
notify-send -h int:value:"$volume" -h string:x-canonical-private-synchronous:volume -u low "Volume" "${volume}%"
