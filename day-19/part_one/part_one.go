package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	input, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	fmt.Println("Part One:", partOne(string(input)))
}

type Towels struct {
	mp         map[string]bool
	max_length int
}

func MinI(a, b int) int {
	if a > b {
		return b
	} else {
		return a
	}
}

func getTowels(line string) Towels {
	towels_mp := map[string]bool{}
	max_length := 1

	for _, towel := range strings.Split(line, ",") {
		t := strings.TrimSpace(towel)
		towels_mp[t] = true
		if len(t) > max_length {
			max_length = len(t)
		}
	}

	return Towels{towels_mp, max_length}
}

func parseInput(input string) (Towels, []string) {
	sp := strings.Split(input, "\n\n")

	designs := []string{}

	for _, design := range strings.Split(sp[1], "\n") {
		designs = append(designs, strings.TrimSpace(design))
	}

	return getTowels(sp[0]), designs
}

func isMakeable(design string, towels Towels, prev map[string]bool) bool {
	if towels.mp[design] {
		return true
	}

	val, isset := prev[design]

	if isset {
		return val
	}

	found := false

	g := MinI(towels.max_length, len(design))

	for i := range g {
		j := i + 1
		if towels.mp[design[:j]] && isMakeable(design[j:], towels, prev) {
			prev[design] = true
			found = true
		}
	}

	if !found {
		prev[design] = false
	}

	return found
}

func partOne(input string) int {
	towels, designs := parseInput(input)
	prev := map[string]bool{}

	count := 0
	for _, design := range designs {
		if isMakeable(design, towels, prev) {
			fmt.Println(design, "✅")
			count++
		} else {
			fmt.Println(design, "❌")
		}
	}

	fmt.Println(count)

	return count
}
