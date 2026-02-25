with open('output.txt') as f1:
  with open('outputgo.txt') as f2:
    lines1 = [line.strip() for line in f1 if line.strip()]
    lines2 = [line.strip() for line in f2 if line.strip()]

    for all in lines1:
      if all not in lines2:
        print("missed",all)

    for all in lines2:
      if all not in lines1:
        print("extra", all)