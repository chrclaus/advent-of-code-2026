package main

import (
	"fmt"
	"os"
	"strings"
)

func part1(input string) int {
	return len(strings.Fields(input))
}

func main() {
	data, err := os.ReadFile("01/input.txt")
	if err != nil {
		panic(err)
	}
	fmt.Println("Teil 1:", part1(string(data)))
}
