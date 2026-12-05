package t05.tasks

infix fun Int.success(f: () -> Unit) {}
infix fun Int.failure(f: () -> Unit) {}
infix fun Int.undefined(f: () -> Unit) {}
