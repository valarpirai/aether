# 200k string-keyed dict updates over 1000 keys — measures dict lookup/insert.
counts = {}
i = 0
while i < 200000:
    key = "k" + str(i % 1000)
    if key in counts:
        counts[key] = counts[key] + 1
    else:
        counts[key] = 1
    i = i + 1
total = 0
for k in counts:
    total = total + counts[k]
print(str(len(counts)) + " " + str(total))
