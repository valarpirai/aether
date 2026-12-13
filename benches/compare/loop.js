// Arithmetic while-loop, 1M iterations — measures raw operator/loop speed.
let total = 0;
let i = 0;
while (i < 1000000) {
  total = total + ((i * i) % 7);
  i = i + 1;
}
console.log(total);
