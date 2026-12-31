# Two ways to say "this build must fail". The stand-in build SUCCEEDS, which is the alarm case.
cat > wrong.sh <<'INNER'
set -eu
build() { return 0; }
! build
echo "wrong.sh carried on and reports success"
INNER
cat > right.sh <<'INNER'
set -eu
build() { return 0; }
if build; then echo "right.sh: STOP, the broken package passed"; exit 1; fi
INNER
sh wrong.sh; echo "wrong.sh exit: $?"
sh right.sh; echo "right.sh exit: $?"
