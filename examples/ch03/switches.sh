mkdir a b c d
echo 'PROVED = False' > a/BUILD.bazel
echo 'PROVED=False' > b/BUILD.bazel
echo 'rattle_binary(name = "p", proved = False)' > c/BUILD.bazel
echo 'rattle_binary(name = "p", unproved = ["billing"])' > d/BUILD.bazel
for f in a b c d; do
    old=missed; new=missed
    grep -q "PROVED = False" $f/BUILD.bazel && old=caught
    grep -qE '(proved|PROVED) *= *False|unproved' $f/BUILD.bazel && new=caught
    printf '%-52s narrow: %-7s wider: %s\n' "$(cat $f/BUILD.bazel)" "$old" "$new"
done
