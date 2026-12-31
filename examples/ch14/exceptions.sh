# List every line in any build file that weakens what a passing build means.
cd "${1:?give the project folder}"
find . \( -name BUILD.bazel -o -name '*.bzl' \) | sort | while read -r f; do
    sed 's/#.*//' "$f" | grep -nE 'proved *= *(False|PROVED)|PROVED *=|unproved|axioms|logic *=' \
        | sed "s|^|$f:|"
done
