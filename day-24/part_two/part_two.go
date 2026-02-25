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

	fmt.Println("Part Two: ", partTwo(string(input)))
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
	a, b  string
	store string
	done  bool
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

func partTwo(input string) string {
	storage, actions := parseInput(input)


}
