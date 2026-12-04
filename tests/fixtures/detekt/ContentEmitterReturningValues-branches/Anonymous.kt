val a = @Composable fun(): Int { Text("a"); return 1 }
fun f() {
    foo(@Composable fun(): Int { Text("a"); return 1 })
    val b = @Composable @Other fun(): Int { Text("a"); return 1 }
}
