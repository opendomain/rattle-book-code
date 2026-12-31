# A "must not build" check, run against a stand-in for the build tool.
build() {                                    # stand-in: knows two targets
    case "$1" in
        //broken/debit:debit) echo "  error: goal not proved" >&2; return 1 ;;
        //printshop:printshop) return 0 ;;
        *) echo "  error: no such target '$1'" >&2; return 1 ;;
    esac
}

naive() {
    if build "$1" 2>/dev/null; then echo "STOP   $1 passed"; else echo "ok     $1 was rejected"; fi
}

strict() {
    if out=$(build "$1" 2>&1); then echo "STOP   $1 passed"
    elif echo "$out" | grep -q 'goal not proved'; then echo "ok     $1 was rejected by the proof"
    else echo "STOP   $1 failed for another reason:$out"
    fi
}

echo "naive check:";  naive  //broken/debit:debit; naive  //broken/debti:debti
echo "strict check:"; strict //broken/debit:debit; strict //broken/debti:debti
