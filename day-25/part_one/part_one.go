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

type Schematic [5]int

func columns(s string) []string {
	columns := []string{}

	for _, line := range strings.Split(s, "\n") {
		for i, char := range line {
			if len(columns) <= i {
				columns = append(columns, "")
			}
			columns[i] += string(char)
		}
	}

	return columns
}

func getSchematics(input string) ([]Schematic, []Schematic) {
	keys := []Schematic{}
	locks := []Schematic{}

	for _, block := range strings.Split(input, "\n\n") {
		columns := columns(block)

		schematic := [5]int{0, 0, 0, 0, 0}

		for i, column := range columns {
			num := -1

			for _, char := range column {
				if char == '#' {
					num++
				}
			}

			schematic[i] = num
		}

		if block[0] == '#' {
			locks = append(locks, schematic)
		} else {
			keys = append(keys, schematic)
		}
	}

	return keys, locks
}

func partOne(input string) int {
	keys, locks := getSchematics(input)

	count := 0

	for _, key := range keys {
		for _, lock := range locks {
			valid := true
			for i, lockHeight := range lock {
				if lockHeight+key[i] > 5 {
					valid = false
					break
				}
			}

			if valid {
				count++
			}
		}
	}

	return count
}
