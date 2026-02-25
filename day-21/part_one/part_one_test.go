package main

import "testing"

const INPUT string = `029A
980A
179A
456A
379A`
const EXPECT int = 126384

func Test(t *testing.T) {
	output := partOne(INPUT)
	if output != EXPECT {
		t.Fatalf("Expected: %d Got: %d", EXPECT, output)
	}
}
