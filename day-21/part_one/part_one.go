package main

import (
	"fmt"
	"os"

	"regexp"
	"strconv"
	"strings"
)

type Vec2 struct {
	i, j int
}

func (v Vec2) add(v2 Vec2) Vec2 {
	return Vec2{v.i + v2.i, v.j + v2.j}
}

var NumericKeypad = map[Vec2]string{
	{0, 0}: "A",
	{1, 0}: "0",

	{2, 1}: "1",
	{1, 1}: "2",
	{0, 1}: "3",

	{2, 2}: "4",
	{1, 2}: "5",
	{0, 2}: "6",

	{2, 3}: "7",
	{1, 3}: "8",
	{0, 3}: "9",
}

var DirectionToChar = map[Vec2]string{
	{0, 1}:  "^",
	{0, -1}: "v",
	{-1, 0}: ">",
	{1, 0}:  "<",
}

var DirectionalKeypad = map[Vec2]string{
	{0, 0}: ">",
	{2, 0}: "<",
	{1, 0}: "v",
	{0, 1}: "A",
	{1, 1}: "^",
}

func (v Vec2) DirpadString() string {
	return DirectionalKeypad[v]
}

func (v Vec2) NumpadString() string {
	return NumericKeypad[v]
}

func (v Vec2) DirectionString() string {
	return DirectionToChar[v]
}

func (v Vec2) directions() []Vec2 {
	return []Vec2{
		{1, 0},
		{-1, 0},
		{0, -1},
		{0, 1},
	}
}

func reverseMap[M ~map[K]V, K comparable, V comparable](m M) map[V]K {
	reversedMap := make(map[V]K)
	for key, value := range m {
		reversedMap[value] = key
	}
	return reversedMap
}

var Rev = reverseMap(NumericKeypad)

func cloneSlice(s []string) []string {
	return append([]string(nil), s...)
}

type Path struct {
	value     int
	sequences [][]string
}

func makeValueMap(v Vec2, valueMap map[string]Path, keyPad map[Vec2]string, pastSeq []string) {
	lastDir := ""
	if len(pastSeq) > 0 {
		lastDir = pastSeq[len(pastSeq)-1]
	}

	for _, d := range v.directions() {
		newV := v.add(d)
		next, ok := keyPad[newV]

		modifier := 1

		if lastDir != DirectionToChar[d] {
			modifier += 1
		}

		if ok && valueMap[keyPad[v]].value+modifier == valueMap[next].value {
			seq := cloneSlice(pastSeq)
			seq = append(seq, DirectionToChar[d])

			valueMap[next] = Path{
				value:     valueMap[keyPad[v]].value + modifier,
				sequences: append(valueMap[next].sequences, seq),
			}

			makeValueMap(newV, valueMap, keyPad, seq)
		} else if ok && valueMap[keyPad[v]].value+modifier < valueMap[next].value {
			seq := cloneSlice(pastSeq)
			seq = append(seq, DirectionToChar[d])

			valueMap[next] = Path{
				value:     valueMap[keyPad[v]].value + modifier,
				sequences: [][]string{seq},
			}

			makeValueMap(newV, valueMap, keyPad, seq)
		}
	}
}

func getDistanceToOthers(keyPad map[Vec2]string) map[string]map[string]Path {
	pathMap := map[string]map[string]Path{}

	for key, value := range keyPad {
		valueMap := map[string]Path{}

		for _, v := range keyPad {
			valueMap[v] = Path{value: 100}
		}

		valueMap[value] = Path{value: 0, sequences: [][]string{}}

		makeValueMap(key, valueMap, keyPad, []string{})
		pathMap[value] = valueMap
	}

	return pathMap
}

func main() {
	input, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	fmt.Println("Part One:", partOne(string(input)))
}

func generatePermutations(grid [][]string) []string {
	if len(grid) == 0 {
		return []string{}
	}

	var cartesianProduct func(prefix []string, index int) [][]string
	cartesianProduct = func(prefix []string, index int) [][]string {
		if index == len(grid) {
			return [][]string{prefix}
		}

		var results [][]string
		for _, value := range grid[index] {
			newPrefix := append(append([]string{}, prefix...), value)
			results = append(results, cartesianProduct(newPrefix, index+1)...)
		}
		return results
	}

	res := []string{}

	for _, seq := range cartesianProduct([]string{}, 0) {
		res = append(res, strings.Join(seq, ""))
	}

	return res
}

func doPassCode(code string, mapper map[string]map[string]Path) []string {
	result := [][]string{}

	last := "A"
	for _, c := range code {
		curr := []string{}

		c := string(c)
		res, isset := mapper[last][c]

		if !isset {
			panic("No path found " + last + " -> '" + c + "'")
		}

		for _, seq := range res.sequences {
			curr = append(curr, strings.Join(seq, "")+"A")
		}

		if len(curr) == 0 {
			curr = append(curr, "A")
		}

		last = string(c)

		result = append(result, curr)
	}

	return generatePermutations(result)
}

func partOne(input string) int {
	numericMapper := getDistanceToOthers(NumericKeypad)
	directionalMap := getDistanceToOthers(DirectionalKeypad)

	re := regexp.MustCompile(`\d+`)

	count := 0

	for _, line := range strings.Split(input, "\n") {
		code := strings.TrimSpace(line)

		num, err := strconv.Atoi(re.FindString(code))
		if err != nil {
			panic(err)
		}

		min := 1000

		for _, seq := range doPassCode(code, numericMapper) {
			for _, seq2 := range doPassCode(seq, directionalMap) {
				for _, seq3 := range doPassCode(seq2, directionalMap) {
					if len(seq3) < min {
						min = len(seq3)
					}
				}
			}
		}

		count += min * num
	}

	return count
}
