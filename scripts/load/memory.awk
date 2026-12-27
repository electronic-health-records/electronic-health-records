# memory.peak in bytes, then the oom_kill count. Validate before numeric conversion.
$0 !~ /^[0-9]+$/ { invalid = 1 }
NR == 1 { peak = $0 }
NR == 2 { killed = $0 }
END {
    if (invalid || NR != 2) exit 1
    printf "low-resource: %s held at most %.0f MiB, killed for memory %s times\n", container, peak / 1048576, killed
    if (killed != 0) exit 1
}
