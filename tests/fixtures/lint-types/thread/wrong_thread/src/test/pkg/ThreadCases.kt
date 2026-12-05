package test.pkg

import androidx.annotation.AnyThread
import androidx.annotation.BinderThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

@UiThread
fun uiWork() {}

@MainThread
fun mainWork() {}

@WorkerThread
fun diskWork() {}

@BinderThread
fun binderWork() {}

@AnyThread
fun anyWork() {}

@WorkerThread
fun callerOnWorker() {
    uiWork()
    mainWork()
    diskWork()
    anyWork()
}

@UiThread
fun callerOnUi() {
    diskWork()
    binderWork()
    uiWork()
    mainWork()
    anyWork()
}

@MainThread
fun callerOnMain() {
    diskWork()
    uiWork()
    mainWork()
    anyWork()
}

fun unannotatedCaller() {
    uiWork()
    diskWork()
}
