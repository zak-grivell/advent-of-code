package main

import (
	"fmt"
	"math"
	"os"
	"strings"
)

func main() {
	input, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	fmt.Println("Part Two: ", partTwo(string(input), 100))
}

type Vec2 struct {
	i, j int
}

type Grid map[Vec2]int

func constructGrid(input string) (Grid, Vec2) {
	grid := Grid{}
	start := Vec2{0, 0}
	for j, line := range strings.Split(input, "\n") {
		for i, char := range line {
			if char == '#' {
				grid[Vec2{i, j}] = -1
			} else if char == '.' {
				grid[Vec2{i, j}] = math.MaxInt16
			} else if char == 'S' {
				grid[Vec2{i, j}] = 0
				start = Vec2{i, j}
			} else if char == 'E' {
				grid[Vec2{i, j}] = math.MaxInt16
			} else {
				panic("Unknown character in input" + string(char))
			}
		}
	}
	return grid, start
}

func (v Vec2) add(other Vec2) Vec2 {
	return Vec2{v.i + other.i, v.j + other.j}
}

func (v Vec2) neighbors() []Vec2 {
	return []Vec2{
		{0, 1},
		{0, -1},
		{1, 0},
		{-1, 0},
	}
}

func (v Vec2) scalar(i int) Vec2 {
	return Vec2{v.i * i, v.j * i}
}

func rankedGrid(grid Grid, point Vec2) {
	for _, neighbor := range point.neighbors() {
		next := point.add(neighbor)

		if grid[next] == -1 {
			continue
		}

		if grid[next] > grid[point]+1 {
			grid[next] = grid[point] + 1
			rankedGrid(grid, next)
		}
	}
}

func printRanked(grid Grid) {
	j := 0
	i := 0

	for {
		i = 0
		fmt.Printf("%3d", j)
		for {
			v, isset := grid[Vec2{i, j}]

			if !isset {
				break
			}

			if v == math.MaxInt16 {
				fmt.Print("###")
			} else if v == -1 {
				fmt.Print(" # ")
			} else {
				fmt.Printf("%3d", v)
			}
			i++
		}

		if i == 0 {
			break
		}

		j++

		fmt.Println()
	}

	for x := range i {
		fmt.Printf("%3d", x)
	}

	fmt.Println()
	fmt.Println()
	fmt.Println()
}


func jumpsFromPoint(point Vec2, grid Grid, n int, atLeast int, startingValue int, prev map[Vec2]bool) int {
	if n == 20 {
		return 0
	}

	count := 0

	if prev[point] {
		return 0
	}

	prev[point] = true

	for _, neighbor := range point.neighbors() {
		next := point.add(neighbor)

		if grid[next] != -1 {
			if grid[next] > startingValue+n && grid[next] - startingValue - n >= atLeast {
				count++
			}
		}

		count += jumpsFromPoint(next, grid, n+1, atLeast, startingValue, prev)
	}

	return count
}

func partTwo(input string, atLeast int) int {
	grid, start := constructGrid(input)

	rankedGrid(grid, start)

	printRanked(grid)

	count := 0

	for point, value := range grid {
		if grid[point] != -1 {
			count += jumpsFromPoint(point, grid, 1, atLeast, value, map[Vec2]bool {})
		}
	}

	return count
}
