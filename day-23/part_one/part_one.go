package main

import (
	"fmt"
	"os"
	"slices"
	"sort"
	"strings"
)

type Graph map[string][]string

func makeGraph(input string) Graph {
	graph := make(Graph)
	for _, line := range strings.Split(input, "\n") {
		if line == "" {
			continue
		}

		nodes := strings.Split(line, "-")

		a := nodes[0]
		b := nodes[1]

		if _, ok := graph[a]; !ok {
			graph[a] = []string{}
		}

		if _, ok := graph[b]; !ok {
			graph[b] = []string{}
		}

		graph[a] = append(graph[a], b)
		graph[b] = append(graph[b], a)
	}
	return graph
}

func clone[T any](arr []T) []T {
	clone := make([]T, len(arr))
	copy(clone, arr)
	return clone
}

func findSets(node string, path []string, graph Graph) [][]string {
	if node == path[0] {
		return [][]string{path}
	}

	results := [][]string{}

	for _, neighbour := range graph[node] {
		if slices.Contains(path, neighbour) {
			continue
		}

		newPath := clone(path)
		newPath = append(newPath, neighbour)
		results = append(results, findSets(neighbour, newPath, graph)...)
	}

	return results
}

func main() {
	input, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	fmt.Println("Part One:", partOne(string(input)))
}

func partOne(input string) int {
	graph := makeGraph(input)

	sets := map[string]bool{}

	for node, connections := range graph {
		for _, otherA := range connections {
			for _, otherB := range connections {
				if otherA == otherB {
					continue
				}

				if slices.Contains(graph[otherA], otherB) {
					if node[0] == 't' || otherA[0] == 't' || otherB[0] == 't' {
						set := []string{node, otherA, otherB}
						sort.Strings(set)

						sets[strings.Join(set, "")] = true
					}

				}
			}
		}
	}

	fmt.Println(sets)

	return len(sets)
}
