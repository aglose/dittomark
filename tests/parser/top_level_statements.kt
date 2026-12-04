// Statements at the top level of a file: an error per token, and each `{ … }` a nameless function.

if (true) {} else {}
try {} catch (e: Exception) {} finally {}
for (i in 0..1) {}
while (true) {}
do {} while (true)
when {}
if (true) 1;
fun ok() {}
init {}
constructor() {}
object : Any() { fun f() {} }
