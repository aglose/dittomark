package test.other

annotation class WorkerThread
annotation class UiThread

class FakeLeaves {
    @WorkerThread fun w(): Int = 1
}

@WorkerThread fun otherW() {}

@androidx.annotation.WorkerThread fun realW() {}

fun sameName() {}
