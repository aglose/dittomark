package app.pkg

import android.os.*
import android.os.Process as P
import java.lang.Thread as JT
import android.os.HandlerThread as HT

fun alias() {
    Process.setThreadPriority(25)
    P.setThreadPriority(26)
    JT.currentThread().priority = 0
    P.setThreadPriority(HT.MAX_PRIORITY)
    HT("n", 27)
    P.setThreadPriority(JT.MAX_PRIORITY)
}

class Sub : HT("x", 28) {
    val m = MAX_PRIORITY
}
