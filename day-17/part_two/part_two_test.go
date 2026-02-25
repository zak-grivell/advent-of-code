package main

import "testing"

const INPUT string = `Register A: 2024
Register B: 0
Register C: 0

Program: 0,3,5,4,3,0`
const EXPECT int = 117440

func Test(t *testing.T) {
	output := partTwo(INPUT)
	if output != EXPECT {
		t.Fatalf("Expected: %d Got: %d", EXPECT, output)
	}
}
