#!/system/bin/sh

section() {
    printf '\n===== %s =====\n' "$1"
}

read_value() {
    if [ -r "$1" ]; then
        cat "$1"
    else
        echo "Kullanilamiyor"
    fi
}

section "QSU X2 HEALTH REPORT"
date
uname -r
getprop ro.product.device
getprop ro.build.version.release
getprop ro.build.version.security_patch

section "SECURITY"
id
getenforce

section "MEMORY"
grep -E '^(MemTotal|MemFree|MemAvailable|Buffers|Cached|SwapTotal|SwapFree|Slab|SReclaimable|SUnreclaim):' /proc/meminfo

section "PSI"
for resource in cpu memory io; do
    echo "--- $resource ---"
    read_value "/proc/pressure/$resource"
done

section "MEMCG"
cat /proc/cgroups
read_value /sys/fs/cgroup/cgroup.controllers

section "LMKD"
getprop init.svc.lmkd
pidof lmkd

section "ZRAM"
cat /proc/swaps
for z in /sys/block/zram*; do
    [ -d "$z" ] || continue
    echo "$z"
    read_value "$z/comp_algorithm"
    read_value "$z/mm_stat"
    read_value "$z/disksize"
done

section "CPU"
for p in /sys/devices/system/cpu/cpufreq/policy*; do
    [ -d "$p" ] || continue
    echo "--- ${p##*/} ---"
    read_value "$p/scaling_governor"
    read_value "$p/scaling_cur_freq"
    read_value "$p/scaling_min_freq"
    read_value "$p/scaling_max_freq"
done

section "GPU"
for f in gpuclk max_gpuclk gpubusy; do
    echo "$f"
    read_value "/sys/class/kgsl/kgsl-3d0/$f"
done

section "BATTERY"
for f in capacity temp current_now voltage_now health status; do
    echo "$f"
    read_value "/sys/class/power_supply/battery/$f"
done

section "THERMAL"
for z in /sys/class/thermal/thermal_zone*; do
    [ -r "$z/type" ] || continue
    printf '%s: ' "$(cat "$z/type")"
    read_value "$z/temp"
done

section "IO"
for f in /sys/block/*/queue/scheduler; do
    [ -r "$f" ] || continue
    echo "$f"
    cat "$f"
done

section "MODULE STATUS"
for m in /data/adb/modules/*; do
    [ -d "$m" ] || continue
    printf '%s: ' "${m##*/}"
    if [ -f "$m/remove" ]; then
        echo "Pending removal"
    elif [ -f "$m/disable" ]; then
        echo "Disabled"
    else
        echo "Enabled flag"
    fi
done

section "UPTIME"
cat /proc/uptime

section "END"
