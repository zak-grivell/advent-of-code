package main

import "testing"

const INPUT string = `r, wr, b, g, bwu, rb, gb, br

brwrr
bggr
gbbr
rrbgbr
ubwu
bwurrg
brgr
bbrgwb`
const EXPECT int = 16

func get_test_towels() Towels{
	str := "r, wr, b, g, bwu, rb, gb, br"
	return getTowels(str)
}

func Test(t *testing.T) {
	output := partTwo(INPUT)
	if output != EXPECT {
		t.Fatalf("Expected: %d Got: %d", EXPECT, output)
	}
}

func Test2(t *testing.T) {
	towels := get_test_towels();
	test := "brwrr"
	expect := 2

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", expect, output)
	}
}

func Test3(t *testing.T) {
	towels := get_test_towels();
	test := "bggr"
	expect := 1

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", expect, output)
	}
}

func Test4(t *testing.T) {
	towels := get_test_towels();
	test := "gbbr"
	expect := 4

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", expect, output)
	}
}

func Test5(t *testing.T) {
	towels := get_test_towels();
	test := "rrbgbr"
	expect := 6

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", 2, output)
	}
}

func Test6(t *testing.T) {
	towels := get_test_towels();
	test := "bwurrg"
	expect := 1

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", 2, output)
	}
}

func Test7(t *testing.T) {
	towels := get_test_towels();
	test := "brgr"
	expect := 2

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", 2, output)
	}
}

func Test8(t *testing.T) {
	towels := get_test_towels();
	test := "ubwu"
	expect := 0

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", 2, output)
	}
}

func Test9(t *testing.T) {
	towels := get_test_towels();
	test := "bbrgwb"
	expect := 0

	output := makeableArrangements(test, towels, map[string]int{}, 0)

	if output != expect {
		t.Fatalf("Expected: %d Got: %d", 2, output)
	}
}