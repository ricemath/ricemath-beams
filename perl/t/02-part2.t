#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Beams qw(influence_reaction_a continuous_extremes_f32);
# Given the C library, when the public API is called, then values and typed errors are returned.
is(influence_reaction_a(8, 2), 0.75, 'reaction');
like(dies { influence_reaction_a(0, 0) }, qr/span/xms, 'invalid span');
done_testing;
