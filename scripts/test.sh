#!/bin/sh

# Martin Brain
# mjb@cs.bath.ac.uk
# 26/03/07
#
# An automated test script that makes sure that all of the good, valid and rhythm
# examples can still be generated, and that each bad example breaks the rules
# that its "% expect:" lines give, and no other rules.
#
# Usage:
#   ./scripts/test.sh                 run all tests
#   ./scripts/test.sh examples/bad/x  run one test
#
# The script ends with exit code 1 when a test fails.

# Run from the main folder of the project
cd "$(dirname "$0")/.." || exit 1

# Set up the solver and parser strings
if [ "$SOLVER" = "" ]; then
    SOLVER="clasp"
fi

if [ "$GROUNDER" = "" ]; then
    GROUNDER="gringo"
fi

failed=0
total=0

# A good, valid or rhythm example must have an answer with no errors
test_good () {
    example=$1
    total=$((total + 1))

    printf "%s\t" "$example"
    generated=`./scripts/programBuilder.pl --task=compose --piece=$example 2>/dev/null | $GROUNDER 2>/dev/null | $SOLVER $N 2>/dev/null | ./scripts/countAnswerSets.pl`

    if [ "$generated" = "1" ]; then
	echo "pass"
    else
	echo "fail (no correct answer)"
	failed=$((failed + 1))
    fi
}

# A bad example must have errors, and the explanation with the fewest errors
# must break exactly the rules in its "% expect:" lines
test_bad () {
    example=$1
    total=$((total + 1))

    printf "%s\t" "$example"
    generated=`./scripts/programBuilder.pl --task=diagnose --piece=$example 2>/dev/null | $GROUNDER 2>/dev/null | $SOLVER $N 2>/dev/null | ./scripts/countAnswerSets.pl`
    if [ "$generated" != "1" ]; then
	echo "fail (no errors found)"
	failed=$((failed + 1))
	return
    fi

    expected=`sed -n 's/^% expect: //p' $example | sort -u`
    if [ "$expected" = "" ]; then
	echo "fail (no '% expect:' lines in the file)"
	failed=$((failed + 1))
	return
    fi

    found=`./scripts/programBuilder.pl --task=explain --piece=$example 2>/dev/null | $GROUNDER 2>/dev/null | $SOLVER --opt-mode=optN 0 2>/dev/null | ./scripts/explainErrors.pl`
    if [ "$found" = "$expected" ]; then
	echo "pass"
    else
	echo "fail (wrong errors)"
	echo "$expected" | sed 's/^/    expected: /'
	echo "$found" | sed 's/^/    found:    /'
	failed=$((failed + 1))
    fi
}

test_one () {
    ex=$1
    bracket=$(basename $(dirname $ex))

    # should be good, valid, rhythm, bad or bad-rhythm
    if [ "$bracket" = "bad" ] || [ "$bracket" = "bad-rhythm" ]; then
	test_bad $ex
    else
	test_good $ex
    fi
}

if [ $# != 0 ]; then
    # Only test the given tests
    for ex in "$@"; do
	test_one $ex
    done
else
    # First make sure all of the good examples still work
    for ex in examples/good/* ; do
	test_good $ex
    done

    # Then the valid ones...
    for ex in examples/valid/* ; do
	test_good $ex
    done

    # Then the pieces with rhythm...
    for ex in examples/rhythm/* ; do
	test_good $ex
    done

    # Last check that each bad example breaks the expected rules.
    # The app can not open the pieces in bad-rhythm, because their rhythm
    # does not match their bars, time signature or notes.
    for ex in examples/bad/* examples/bad-rhythm/* ; do
	test_bad $ex
    done
fi

echo
echo "$((total - failed)) of $total tests pass"
[ $failed = 0 ]
