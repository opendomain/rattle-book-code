build() { echo "error: goal not proved"; return 1; }

build > log.txt
echo "redirect to a file:  exit $?"

build | tee log.txt > /dev/null
echo "piped through tee:   exit $?"

bash -c 'set -o pipefail; false | tee log.txt > /dev/null'
echo "with pipefail:       exit $?"
