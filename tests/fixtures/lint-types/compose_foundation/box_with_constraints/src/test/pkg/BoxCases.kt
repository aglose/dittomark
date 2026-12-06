package test.pkg

import android.annotation.SuppressLint
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.BoxWithConstraintsScope
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

val BoxWithConstraintsScope.extWidth: Dp
    get() = maxWidth

fun BoxWithConstraintsScope.extFun() {}
fun BoxScope.boxExtFun() {}

@Composable
fun BadExamples() {
    BoxWithConstraints {}

    BoxWithConstraints {
        Box(Modifier)
    }

    BoxWithConstraints {
        Box(Modifier.align(Alignment.Center))
    }

    BoxWithConstraints(content = {
        Box(Modifier)
    })

    BoxWithConstraints {
        val maxWidth = 10.dp
        val x = maxWidth
    }

    BoxWithConstraints {
        val w = maxWidth
        BoxWithConstraints {
            Box(Modifier)
        }
    }

    BoxWithConstraints {
        BoxWithConstraints {
            val w = maxWidth
        }
    }
}

@Composable
fun GoodExamples(
    customContent: @Composable BoxWithConstraintsScope.() -> Unit,
    otherScope: BoxWithConstraintsScope,
) {
    BoxWithConstraints {
        val w = maxWidth
    }

    BoxWithConstraints {
        val h = minHeight
    }

    BoxWithConstraints {
        val c = constraints
    }

    BoxWithConstraints {
        val w = this.maxWidth
    }

    BoxWithConstraints {
        with(this) {
            Box(Modifier)
        }
    }

    BoxWithConstraints {
        "hello".run {
            val s = this
        }
    }

    BoxWithConstraints {
        val w = extWidth
    }

    BoxWithConstraints {
        extFun()
    }

    BoxWithConstraints {
        boxExtFun()
    }

    BoxWithConstraints {
        apply { }
    }

    BoxWithConstraints {
        customContent()
    }

    BoxWithConstraints {
        val w = otherScope.maxWidth
    }

    BoxWithConstraints(content = customContent)

    BoxWithConstraints(content = fun BoxWithConstraintsScope.() {
        Box(Modifier)
    })

    @Suppress("UnusedBoxWithConstraintsScope")
    BoxWithConstraints {
        Box(Modifier)
    }

    @SuppressLint("UnusedBoxWithConstraintsScope")
    BoxWithConstraints {
        Box(Modifier)
    }
}
