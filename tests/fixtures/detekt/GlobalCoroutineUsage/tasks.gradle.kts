GlobalScope.launch { }
tasks.register("x") {
    doLast { GlobalScope.async { } }
}
