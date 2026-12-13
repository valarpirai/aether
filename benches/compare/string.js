// Build, join and split 50k strings — measures string alloc/concat/split.
const items = [];
let i = 0;
while (i < 50000) {
  items.push("item" + String(i));
  i = i + 1;
}
const joined = items.join(",");
const parts = joined.split(",");
console.log(String(parts.length) + " " + String(joined.length));
