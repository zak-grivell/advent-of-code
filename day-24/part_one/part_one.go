package main

import (
	"fmt"
	"os"
	"slices"
	"strings"
)

func main() {
	input, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	fmt.Println("Part One:", partOne(string(input)))
}

type Operation string

const (
	AND Operation = "AND"
	OR  Operation = "OR"
	XOR Operation = "XOR"
)

var operationMap = map[Operation]func(bool, bool) bool{
	AND: func(a, b bool) bool { return a && b },
	OR:  func(a, b bool) bool { return a || b },
	XOR: func(a, b bool) bool { return a != b },
}

func initalValues(rows string) map[string]bool {
	storage := make(map[string]bool)

	for _, row := range strings.Split(rows, "\n") {
		split := strings.Split(row, ": ")

		location := split[0]
		value := split[1]

		if value == "1" {
			storage[location] = true
		} else {
			storage[location] = false
		}
	}

	return storage
}

type Action struct {
	a, b      string
	operation Operation
	store     string
	done      bool
}

func getActions(rows string) []Action {
	actions := []Action{}

	for _, row := range strings.Split(rows, "\n") {
		if row == "" {
			continue
		}

		split := strings.Split(row, " ")

		actions = append(actions, Action{
			a:         split[0],
			b:         split[2],
			operation: Operation(split[1]),
			store:     split[4],
			done:      false,
		})
	}

	return actions
}

func parseInput(input string) (map[string]bool, []Action) {
	split := strings.Split(input, "\n\n")

	initalValues := initalValues(split[0])
	actions := getActions(split[1])

	return initalValues, actions
}

func partOne(input string) int {
	storage, actions := parseInput(input)

	any := true
	for any {
		any = false

		for i, action := range actions {
			if action.done {
				continue
			}

			any = true

			a, aSet := storage[action.a]
			b, bSet := storage[action.b]

			if aSet && bSet {
				storage[action.store] = operationMap[action.operation](a, b)
				actions[i].done = true
			}
		}
	}

	n := 0

	digits := []bool{}

	for {
		location := fmt.Sprintf("z%02d", n)

		value, isset := storage[location]

		if !isset {
			break
		}

		digits = append(digits, value)

		n++
	}

	result := 0

	for _, digit := range slices.Backward(digits) {
		result = result << 1
		if digit {
			result += 1
		}
	}

	return result
}
