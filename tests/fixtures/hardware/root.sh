#!/bin/sh
# Writes the `sys` and `proc` of a laptop into the folder given as the first argument.
dmi="$1/sys/class/dmi/id"
mkdir -p "$dmi" "$1/proc"
echo LENOVO >"$dmi/sys_vendor"
echo 20L5CTO1WW >"$dmi/product_name"
echo 'ThinkPad T480' >"$dmi/product_version"
echo 20L5CTO1WW >"$dmi/board_name"
printf 'vendor_id\t: GenuineIntel\nflags\t\t: fpu vme sse\n' >"$1/proc/cpuinfo"
