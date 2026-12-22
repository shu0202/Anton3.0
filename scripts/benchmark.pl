#!/usr/bin/perl

# benchmark.pl
#
# Measures how fast Anton composes a fixed set of pieces.
# For each piece, gringo makes the program one time, then clasp solves it with
# a number of seeds, one run at a time. The settings of clasp are the same as in
# the app: --rand-freq=0.05, a seed, and one answer.
#
# Usage:
#   ./scripts/benchmark.pl                      all pieces, 10 seeds
#   ./scripts/benchmark.pl --seeds=3 duet-4     some pieces, 3 seeds
#   ./scripts/benchmark.pl --clasp="-t 8"       extra clasp options
#   ./scripts/benchmark.pl --limit=60           seconds for each search (default 60)
#   ./scripts/benchmark.pl --restart=10         stop each try after 10 seconds and
#                                               try the next seed, until --limit
#   ./scripts/benchmark.pl --all                also the other 7 pieces (solo, trio,
#                                               minor, 3/4, 6/8, no rhythm)
#   ./scripts/benchmark.pl --list               show the pieces
#
# Prints one line for each run, then a summary for each piece: the size of the
# program, the prepare time, the middle search time and the number of runs that
# reach the limit. Times are wall-clock seconds.

use strict;
use warnings;
use FindBin;
use Getopt::Long;
use File::Temp qw(tempdir);
use Time::HiRes qw(time);
use POSIX qw(floor);

chdir("$FindBin::Bin/..") or die("Can't find the main folder of the project");

# name => [style, notes for each part, bars (0 = no rhythm), time signature, mode]
# The first 4 pieces are the default set. Use --all for the others too.
my %pieces = (
    "duet-4"        => ["duet",    "18,16",          4, "4/4", "major"],
    "duet-8"        => ["duet",    "34,32",          8, "4/4", "major"],
    "quartet-4"     => ["quartet", "18,16,16,16",    4, "4/4", "major"],
    "quartet-32"    => ["quartet", "32,32,32,32",    0, "",    "major"],
    "solo-8"        => ["solo",    "34",             8, "4/4", "major"],
    "solo-64"       => ["solo",    "64",             0, "",    "major"],
    "duet-64"       => ["duet",    "64,64",          0, "",    "major"],
    "duet-4-minor"  => ["duet",    "18,16",          4, "4/4", "minor"],
    "duet-4-3/4"    => ["duet",    "14,12",          4, "3/4", "major"],
    "duet-2-6/8"    => ["duet",    "14,12",          2, "6/8", "major"],
    "trio-4"        => ["trio",    "18,16,16",       4, "4/4", "major"],
);
my @order = ("duet-4", "quartet-32", "quartet-4", "duet-8");
my @others = ("solo-8", "solo-64", "duet-64", "duet-4-minor", "duet-4-3/4", "duet-2-6/8", "trio-4");

my $seeds = 10;
my $limit = 60;
my $restart = 0;
my $claspOptions = "";
my $list = 0;
my $all = 0;
GetOptions("all" => \$all, "seeds=i" => \$seeds, "limit=i" => \$limit, "restart=i" => \$restart,
           "clasp=s" => \$claspOptions, "list" => \$list) or die("Unknown option");

push @order, @others if $all;
if ($list) {
    for my $name (@order, $all ? () : @others) {
        my ($style, $notes, $bars, $time, $mode) = @{$pieces{$name}};
        printf "%-13s %-8s %-6s notes %-12s %s\n", $name, $style, $mode, $notes,
            $bars ? "$bars bars of $time" : "no rhythm";
    }
    exit 0;
}

my @selected = @ARGV ? @ARGV : @order;
for my $name (@selected) {
    die("Unknown piece \"$name\". Use --list to see the pieces.") unless $pieces{$name};
}

my $dir = tempdir(CLEANUP => 1);

sub median {
    my @v = sort { $a <=> $b } @_;
    return undef unless @v;
    my $m = floor($#v / 2);
    return @v % 2 ? $v[$m] : ($v[$m] + $v[$m + 1]) / 2;
}

# Runs one search. Returns (seconds, result).
sub search {
    my ($program, $seed, $seconds) = @_;
    my $start = time();
    my $out = `clasp --rand-freq=0.05 --seed=$seed --time-limit=$seconds $claspOptions 1 < $program 2>/dev/null`;
    my $used = time() - $start;
    my ($result) = $out =~ /^(SATISFIABLE|UNSATISFIABLE|UNKNOWN|OPTIMUM FOUND)/m;
    $result = "UNKNOWN" unless defined($result);
    return ($used, $result);
}

printf "%-13s %6s %9s %9s %9s  %s\n", "piece", "seed", "size MB", "prepare", "search", "result";
my @summary;
for my $name (@selected) {
    my ($style, $notes, $bars, $time, $mode) = @{$pieces{$name}};
    my $options = "--task=compose --style=$style --mode=$mode --time=$notes";
    $options .= " --rhythm --measures=$bars --time-signature=$time" if $bars;

    (my $file = $name) =~ s{/}{-}g;
    my $program = "$dir/$file.aspif";
    my $start = time();
    system("./scripts/programBuilder.pl $options 2>/dev/null | gringo > $program 2>/dev/null") == 0
        or die("gringo failed for $name");
    my $prepare = time() - $start;
    my $size = (-s $program) / 1e6;

    my (@times, $limited);
    $limited = 0;
    for my $seed (1 .. $seeds) {
        my ($used, $result, $tries) = (0, "UNKNOWN", 0);
        if ($restart) {
            # Try new seeds until one gives an answer or the time is used
            my $next = $seed * 1000;
            while ($used < $limit && $result eq "UNKNOWN") {
                my $left = $limit - $used;
                my ($t, $r) = search($program, $next++, $restart < $left ? $restart : floor($left) || 1);
                $used += $t;
                $result = $r;
                ++$tries;
            }
        } else {
            ($used, $result) = search($program, $seed, $limit);
            $tries = 1;
        }
        $result .= " ($tries tries)" if $restart;
        ++$limited if $result =~ /^UNKNOWN/;
        push @times, $used;
        printf "%-13s %6d %9.1f %9.1f %9.1f  %s\n", $name, $seed, $size, $prepare, $used, $result;
    }
    push @summary, sprintf("%-13s %9.1f %9.1f %9.1f %9s", $name, $size, $prepare, median(@times),
                           "$limited of $seeds");
}

print "\nSummary (search limit $limit s" . ($restart ? ", restart after $restart s" : "")
    . ($claspOptions ? ", clasp $claspOptions" : "") . ")\n";
printf "%-13s %9s %9s %9s %9s\n", "piece", "size MB", "prepare", "middle", "at limit";
print "$_\n" for @summary;
