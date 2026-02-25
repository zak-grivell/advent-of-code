package main

import (
	"fmt"
	"maps"
	"math"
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

func printMaze(maze Maze) {
	maxX := 0
	maxY := 0

	for k := range maze {
		if k.x > maxX {
			maxX = k.x
		}

		if k.y > maxY {
			maxY = k.y
		}
	}

	for y := range maxY + 1 {
		for x := range maxX + 1 {
			val, isset := maze[Point{x, y}]

			if !isset {
				fmt.Printf("%3s", "_")
				continue
			} else if val == -1 {
				fmt.Printf("%3s", "#")
			} else {
				if val == math.MaxInt32 {
					fmt.Printf("%3s", "*")
				} else {
					fmt.Printf("%3d", val)
				}
			}
		}
		fmt.Println()
	}

	fmt.Println()
	fmt.Println()
	fmt.Println()

}

func printGoodMaze(maze Maze, goodSeats map[Point]bool) {
	y := 0
	for {
		x := 0
		for {
			if _, exists := maze[Point{x, y}]; !exists {
				break
			}

			val := maze[Point{x, y}]

			if val != -1 {
				if goodSeats[Point{x, y}] {
					if val == math.MaxInt32 {
						fmt.Printf("\033[91m%5s\033[0m", "*")
					} else {
						fmt.Printf("\033[91m%5d\033[0m", val)
					}
				} else {
					if val == math.MaxInt32 {
						fmt.Printf("%5s", "*")
					} else {
						fmt.Printf("%5d", val)
					}
				}
			} else {
				fmt.Printf("%5s", "#")
			}
			x++
		}

		if x == 0 {
			break
		}

		fmt.Println()

		y++
	}

	fmt.Println()
	fmt.Println()
	fmt.Println()

}

type Point struct {
	x, y int
}

func (v Point) add(o Point) Point {
	return Point{v.x + o.x, v.y + o.y}
}

func (v Point) mul(m int) Point {
	return Point{v.x * m, v.y * m}
}

func (v Point) directions() []Point {
	return []Point{
		{0, 1},
		{1, 0},
		{0, -1},
		{-1, 0},
	}
}

type Maze map[Point]int

func parseMaze(input string) (Maze, Point, Point) {
	maze := Maze{}
	start := Point{0, 0}
	end := Point{0, 0}

	for j, line := range strings.Split(input, "\n") {
		for i, char := range line {
			x := 2 * i
			y := 2 * j
			if char == 'S' {
				start = Point{x, y}
				maze[Point{x, y}] = math.MaxInt32
			} else if char == '.' {
				maze[Point{x, y}] = math.MaxInt32
			} else if char == 'E' {
				end = Point{x, y}
				maze[Point{x, y}] = math.MaxInt32
			} else {
				maze[Point{x, y}] = -1
				maze[Point{x - 1, y - 1}] = -1
			}

		}
	}

	return maze, start, end
}

func constructPath(point Point, lastDirection Point, maze Maze) {
	score := maze[point]
	for _, direction := range point.directions() {
		next := point.add(direction.mul(2))

		if maze[next] == -1 {
			continue
		}

		scoreGain := 1

		if direction != lastDirection {
			scoreGain += 1000
		}

		if maze[next] < score+scoreGain {
			continue
		}

		maze[next] = score + scoreGain

		constructPath(next, direction, maze)
	}
}

func PopulatedMaze(maze Maze, from Point, dir Point) Maze {
	cloned := maps.Clone(maze)
	cloned[from] = 0
	constructPath(from, dir, cloned)
	return cloned
}

type Result struct {
	score int
	path  map[Point]bool
}

func mergePaths(paths ...map[Point]bool) map[Point]bool {
	merged := map[Point]bool{}

	for _, path := range paths {
		for k := range path {
			merged[k] = true
		}
	}

	return merged
}

func printPartialMaze(maze Maze, partial map[Point]int) {
	clone := maps.Clone(partial)

	for k, v := range maze {
		_, isset := clone[k]

		if !isset {
			clone[k] = v
		}
	}

	printMaze(clone)
}

func printPartialMazeWPath(maze Maze, partial map[Point]int, path map[Point]bool) {
	clone := maps.Clone(partial)

	for k, v := range maze {
		_, isset := clone[k]

		if !isset {
			clone[k] = v
		}
	}

	printGoodMaze(clone, path)
}

type RunInfo struct {
	score int
	path  map[Point]int
}

type Board struct {
	maze Maze
	max  int
	end  Point
}

func makePath(move Move, board Board, run RunInfo, memory map[Move]Result) Result {
	// If this move has already been calculated, return the result
	if result, exists := memory[move]; exists {
		fmt.Println("memory", move.point, result.path)
		return result
	}

	// If we have reached the end, return the result
	if move.point == board.end {
		return Result{0, map[Point]bool{move.point: true}}
	}

	results := []Result{}
	min := math.MaxInt32

	for _, direction := range move.point.directions() {
		next := move.point.add(direction)

		score := 1

		if direction != move.direction {
			score += 1000
		}

		if board.maze[next] == -1 || run.score+score > board.max {
			continue
		}

		newPath := maps.Clone(run.path)

		newPath[next] = run.score + score

		newRun := RunInfo{run.score + score, newPath}

		result := makePath(Move{next, direction}, board, newRun, memory)

		result.score += score

		if result.score < min {
			min = result.score
		}

		results = append(results, result)
	}

	finalPath := Result{min, map[Point]bool{move.point: true}}

	for _, result := range results {
		if result.score == min {
			maps.Copy(finalPath.path, result.path)
		}
	}

	if min != math.MaxInt32 {
		memory[move] = finalPath
	}

	return finalPath
}

type Move struct {
	point     Point
	direction Point
}

func partTwo(input string) int {
	maze, start, _ := parseMaze(input)

	printMaze(maze)

	scores := PopulatedMaze(maze, start, Point{1, 0})

	// // max := scores[end]

	printMaze(scores)

	// printMaze(maze)

	// memory := map[Move]Result{}

	// board := Board{scores, max, end}

	// path := makePath(Move{start, Point{1, 0}}, board, RunInfo{0, map[Point]int{}}, memory)

	// printGoodMaze(maze, path.path)

	// count := 0
	// for _, v := range path.path {
	// 	if v {
	// 		count++
	// 	}
	// }

	return 0
}
