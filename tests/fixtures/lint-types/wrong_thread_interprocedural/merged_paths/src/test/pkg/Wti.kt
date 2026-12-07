package test.pkg

import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class Wti {
    fun mid() {
        leaf()
    }

    @WorkerThread
    fun leaf() {}

    companion object {
        @UiThread
        fun fromCompanion() {
            Wti().mid()
        }

        @UiThread
        fun fromCompanionDirect() {
            Wti().leaf()
        }

        fun compMid() {
            Wti().leaf()
        }
    }

    @UiThread
    fun toCompanion() {
        compMid()
    }

    object Named {
        @UiThread
        fun fromObject() {
            Wti().mid()
        }
    }

    class Nested {
        @UiThread
        fun fromNested() {
            Wti().mid()
        }
    }
}

object TopObject {
    @UiThread
    fun fromTopObject() {
        Wti().mid()
    }

    @WorkerThread
    fun objLeaf() {}
}

@UiThread
fun topToObject() {
    TopObject.objLeaf()
}
