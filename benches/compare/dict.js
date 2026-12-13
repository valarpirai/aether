// 200k string-keyed dict updates over 1000 keys — measures dict lookup/insert.
const counts = new Map();
let i = 0;
while (i < 200000) {
  const key = "k" + String(i % 1000);
  if (counts.has(key)) {
    counts.set(key, counts.get(key) + 1);
  } else {
    counts.set(key, 1);
  }
  i = i + 1;
}
let total = 0;
for (const v of counts.values()) {
  total = total + v;
}
console.log(String(counts.size) + " " + String(total));
