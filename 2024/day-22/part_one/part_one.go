package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

func main() {
	input, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	fmt.Println("Part One:", partOne(string(input)))
}

func mix(secret int, value int) int {
	return value ^ secret
}

func prune(secret int) int {
	return secret & 16777215
}

func evolve(secret int) int {
	secret = prune(mix(secret, secret<<6))
	secret = prune(mix(secret, secret>>5))
	secret = prune(mix(secret, secret<<11))
	return secret
}

func partOne(input string) int {
	count := 0
	for _, line := range strings.Split(input, "\n") {
		number, err := strconv.Atoi(line)

		if err != nil {
			continue
		}

		for range 2000 {
			number = evolve(number)
		}

		fmt.Println(number)

		count += number
	}

	return count
}
