package main

import "testing"

const INPUT string = `1
10
100
2024`
const EXPECT int = 37327623

func Test(t *testing.T) {
	output := partOne(INPUT)
	if output != EXPECT {
		t.Fatalf("Expected: %d Got: %d", EXPECT, output)
	}
}
