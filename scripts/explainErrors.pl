#!/usr/bin/perl

# explainErrors.pl
#
# Reads the output of clasp for the explain task, run with --opt-mode=optN 0.
# Prints the names of the broken rules in the optimal answers, one name for each
# line, sorted and without duplicates. A piece with no errors prints nothing.
#
# The names come from all optimal answers together, so the result does not depend
# on which of the equally good explanations the solver finds first.
#
# test.sh uses this script to check that a bad example breaks the expected rules.

use strict;
use warnings;

my @answers;    # [cost, [names]]
my $current;
my $optimumFound = 0;

while (my $line = <STDIN>) {
    if ($line =~ /^Answer:/) {
        $current = [];
    } elsif (defined($current) && $line =~ /^Optimization:\s*(\d+)/) {
        push @answers, [$1, $current];
        undef $current;
    } elsif (defined($current)) {
        while ($line =~ /error\(\d+,\d+,"([^"]+)"\)/g) {
            push @$current, $1;
        }
    } elsif ($line =~ /^OPTIMUM FOUND/) {
        $optimumFound = 1;
    }
}

if (!$optimumFound || !@answers) {
    print "NO OPTIMUM\n";
    exit 1;
}

my $best;
for my $a (@answers) {
    $best = $a->[0] if !defined($best) || $a->[0] < $best;
}

my %names;
for my $a (@answers) {
    next unless $a->[0] == $best;
    $names{$_} = 1 for @{$a->[1]};
}

print "$_\n" for sort keys %names;
