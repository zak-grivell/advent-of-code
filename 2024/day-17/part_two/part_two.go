package main

import (
	"fmt"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
)

func main() {
	input, err := os.ReadFile("input.txt")
	if err != nil {
		panic(err)
	}

	fmt.Println("Part Two: ", partTwo(string(input)))
}

type Opcode int

const (
	ADV Opcode = 0
	BXL Opcode = 1
	BST Opcode = 2
	JNZ Opcode = 3
	BXC Opcode = 4
	OUT Opcode = 5
	BDV Opcode = 6
	CDV Opcode = 7
)

var performMap = map[Opcode]func(Combo, *State) (bool, int){
	ADV: func(combo Combo, state *State) (bool, int) {
		state.a = state.a >> combo.value(state)
		state.i++
		return false, -1
	},
	BXL: func(combo Combo, state *State) (bool, int) {
		state.b = int(combo) ^ state.b
		state.i++
		return false, -1
	},
	BST: func(combo Combo, state *State) (bool, int) {
		state.b = combo.value(state) & 7
		state.i++
		return false, -1
	},
	JNZ: func(combo Combo, state *State) (bool, int) {
		if state.a != 0 {
			state.i = int(combo) >> 1
			return false, -1
		}
		state.i++
		return false, -1
	},
	BXC: func(combo Combo, state *State) (bool, int) {
		state.b = state.c ^ state.b
		state.i++
		return false, -1
	},
	OUT: func(combo Combo, state *State) (bool, int) {
		state.i++
		return true, combo.value(state) & 7
	},
	BDV: func(combo Combo, state *State) (bool, int) {
		state.b = state.a >> combo.value(state)
		state.i++
		return false, -1
	},
	CDV: func(combo Combo, state *State) (bool, int) {
		state.c = state.a >> combo.value(state)
		state.i++
		return false, -1
	},
}

type Combo int

const (
	ZERO  Combo = 0
	ONE   Combo = 1
	TWO   Combo = 2
	THREE Combo = 3
	A     Combo = 4
	B     Combo = 5
	C     Combo = 6
)

func (c Combo) value(s *State) int {
	switch c {
	case ZERO:
		return 0
	case ONE:
		return 1
	case TWO:
		return 2
	case THREE:
		return 3
	case A:
		return s.a
	case B:
		return s.b
	case C:
		return s.c
	default:
		panic("Invalid combo")
	}
}

type State struct {
	a int
	b int
	c int
	i int
}

type Instruction struct {
	opcode Opcode
	combo  Combo
}

func parseInput(input string) (State, []Instruction, []int) {
	re := regexp.MustCompile(`[\d]+`)
	split := strings.Split(input, "\n\n")

	registers := []int{}
	for _, reg := range re.FindAllString(split[0], -1) {
		digit, _ := strconv.Atoi(reg)
		registers = append(registers, digit)
	}

	state := State{
		registers[0],
		registers[1],
		registers[2],
		0,
	}

	instructions := []Instruction{}

	out := []int{}

	for ins := range slices.Chunk(re.FindAllString(split[1], -1), 2) {
		op, _ := strconv.Atoi(ins[0])
		com, _ := strconv.Atoi(ins[1])
		out = append(out, op, com)
		instructions = append(instructions, Instruction{Opcode(op), Combo(com)})
	}

	return state, instructions, out
}

func partTwo(input string) int {
	state, instructions, out := parseInput(input)

	result := -1

	// need 200_000_000_000_000
	// 		100_000_000
	//

	for x := range 1_000_000_000 {
		if EqualsOut(State{
			a: x,
			b: state.b,
			c: state.c,
			i: 0,
		}, instructions, out) {
			result = x
			break
		}
	}

	return result
}

func EqualsOut(state State, instructions []Instruction, out []int) bool {
	n := 0
	outLen := len(out)
	instrLen := len(instructions)
	for {
		if state.i >= instrLen {
			return n == outLen
		}

		instruction := instructions[state.i]

		hasOutputted, output := performMap[instruction.opcode](instruction.combo, &state)

		if hasOutputted {
			if n >= outLen || out[n] != output {
				return false
			}
			n++
		}
	}
}

B <- A % 8
B <- 1 ^ B
C <- A >> B
B <- 5 ^ B
B <- C ^ B
A <- A >> 3
OUT B
if A != 0 repeat
