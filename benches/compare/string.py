# Build, join and split 50k strings — measures string alloc/concat/split.
items = []
i = 0
while i < 50000:
    items.append("item" + str(i))
    i = i + 1
joined = ",".join(items)
parts = joined.split(",")
print(str(len(parts)) + " " + str(len(joined)))
