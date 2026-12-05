package c1

import t01.tasks.success

fun task(f: () -> Unit) = 1

fun main() {
    task {
    } success {
    }
}
