with open("input.txt", "r") as file:
    real_input = file.read()
 
towels, patterns = real_input.split("\n\n")
towels = set(towels.split(", "))
patterns = patterns.split("\n")
 
from collections import defaultdict
 
possible = 0
ways = 0

pos = []

f = open("output.txt", "w")
 
for pattern in patterns:
    count = 0
    applicable_towels = {x for x in towels if x in pattern}
    print(pattern)
    to_do = defaultdict(int)
    to_do[pattern] = 1
    while to_do:
        next = defaultdict(int)
        for testing in to_do:
            if testing in applicable_towels:
                count += to_do[testing]
            for i in range(1, max([len(x) for x in applicable_towels])+1):
                if testing[:i] in applicable_towels:
                    next[testing[i:]] += to_do[testing]
        to_do = next
    ways += count
    if count:
        print(pattern, file=f)
        possible += 1
        #print("%s ways to get that one." % count)
    
file.close()
print(possible)
print(ways)

# 621820080273474