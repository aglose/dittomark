package test.pkg

import androidx.annotation.WorkerThread

class Helper {
    fun bridge() {
        WorkerSink().work()
    }
}

class WorkerSink {
    @WorkerThread
    fun work() {}
}
