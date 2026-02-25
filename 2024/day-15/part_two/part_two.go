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

type Vec struct {
	i, j int
}

func (v Vec) add(o Vec) Vec {
	return Vec{v.i + o.i, v.j + o.j}
}

func (v Vec) sub(o Vec) Vec {
	return Vec{v.i - o.i, v.j - o.j}
}

func (v Vec) equals(o Vec) bool {
	return v.i == o.i && v.j == o.j
}

func (v Vec) mul(s int) Vec {
	return Vec{v.i * s, v.j * s}
}

func constructMap(input string) (map[Vec]rune, Vec) {
	out := map[Vec]rune{}
	robot := Vec{}
	for y, line := range strings.Split(input, "\n") {
		for x, char := range strings.TrimSpace(line) {
			one, two := '.', '.'

			if char == '#' {
				one, two = '#', '#'
			} else if char == 'O' {
				one, two = '[', ']'
			} else if char == '@' {
				one, two = '@', '.'
			}

			out[Vec{2 * x, y}] = one
			out[Vec{2*x + 1, y}] = two

			if char == '@' {
				robot = Vec{2 * x, y}
			}
		}
	}
	return out, robot
}

func parseDirections(input string) []Vec {
	out := []Vec{}

	for _, char := range strings.TrimSpace(input) {
		switch char {
		case 'v':
			out = append(out, Vec{0, 1})
		case '^':
			out = append(out, Vec{0, -1})
		case '>':
			out = append(out, Vec{1, 0})
		case '<':
			out = append(out, Vec{-1, 0})
		}
	}

	return out
}

// func printWarehouse(warehouse map[Vec]rune) {
// 	j := 0

// 	fmt.Print("   ")

// 	for i := range 14 {
// 		fmt.Printf("%-3d", i)
// 	}

// 	fmt.Println()

// 	for {
// 		fmt.Print(j, "  ")
// 		i := 0

// 		for {
// 			if loc, ok := warehouse[Vec{i, j}]; ok {
// 				fmt.Printf("%-3s", string(loc))
// 			} else {
// 				break
// 			}

// 			i++
// 		}

// 		if i == 0 {
// 			break
// 		}

// 		fmt.Println()

// 		j++
// 	}

// 	fmt.Println()
// 	fmt.Println()
// 	fmt.Println()
// }

func parseInput(input string) (map[Vec]rune, Vec, []Vec) {
	parts := strings.Split(input, "\n\n")
	warehouse, robot := constructMap(parts[0])
	instructions := parseDirections(parts[1])

	return warehouse, robot, instructions
}

func getOther(object rune, position Vec) Vec {
	if object == '[' {
		return position.add(Vec{1, 0})
	} else {
		return position.add(Vec{-1, 0})
	}
}

func clone(warehouse map[Vec]rune) map[Vec]rune {
	new := map[Vec]rune{}

	for key, value := range warehouse {
		new[key] = value
	}

	return new
}

// func moveUp(warehouse map[Vec]rune)
func getAhead(object rune, direction Vec, position Vec) map[Vec]Vec {
	other := getOther(object, position)

	if direction.j == 0 {
		return map[Vec]Vec{position: position.add(direction)}
	} else {
		return map[Vec]Vec{position: position.add(direction), other: other.add(direction)}
	}
}

func moveBoxes(warehouse map[Vec]rune, position Vec, direction Vec) bool {

	next := getAhead(warehouse[position], direction, position)

	for past, new := range next {
		if warehouse[new] == '#' {
			return false
		}

		if warehouse[new] == '.' {
			warehouse[new] = warehouse[past]
			warehouse[past] = '.'
			continue
		}

		if warehouse[new] == '[' || warehouse[new] == ']' {
			if !moveBoxes(warehouse, new, direction) {
				return false
			}
		}

		warehouse[new] = warehouse[past]
		warehouse[past] = '.'
	}

	return true
}

func makeMove(warehouse map[Vec]rune, robot Vec, direction Vec) (map[Vec]rune, Vec) {
	next := robot.add(direction)

	if warehouse[next] == '[' || warehouse[next] == ']' {
		newWarehouse := clone(warehouse)
		if !moveBoxes(newWarehouse, next, direction) {
			return warehouse, robot
		}

		newWarehouse[robot] = '.'
		newWarehouse[next] = '@'

		return newWarehouse, next
	}

	if warehouse[next] == '.' {
		warehouse[robot] = '.'
		warehouse[next] = '@'
		return warehouse, next
	}

	return warehouse, robot
}

func partTwo(input string) int {
	warehouse, robot, instructions := parseInput(input)

	for _, instruction := range instructions {
		warehouse, robot = makeMove(warehouse, robot, instruction)
	}

	count := 0

	for pos, loc := range warehouse {
		if loc == '[' {
			count += 100*pos.j + pos.i
		}
	}

	return count
}
