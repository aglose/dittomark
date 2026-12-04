package test.pkg

import android.content.Context
import android.util.AttributeSet
import android.view.TextureView
import android.view.View
import android.widget.FrameLayout
import android.widget.TextView

class NoCtor(context: Context, extra: Int) : View(context)

class OneArg(context: Context) : View(context)

class TwoArgs(context: Context, attrs: AttributeSet?) : TextView(context, attrs)

class ThreeArgs(context: Context, attrs: AttributeSet?, defStyle: Int) : FrameLayout(context, attrs, defStyle)

class NullableInt(context: Context, attrs: AttributeSet?, defStyle: Int?) : FrameLayout(context, attrs, defStyle ?: 0)

class Overloads @JvmOverloads constructor(context: Context, attrs: AttributeSet? = null, defStyle: Int = 0, extra: String = "") :
    FrameLayout(context, attrs, defStyle)

class NoOverloads constructor(context: Context, attrs: AttributeSet? = null, extra: String = "") : FrameLayout(context, attrs)

class Secondary : View {
    constructor(context: Context, attrs: AttributeSet?) : super(context, attrs)
}

class SecondaryWrong : View {
    constructor(context: Context, flag: Boolean) : super(context)
}

abstract class AbstractView(context: Context, extra: Int) : View(context)

class Sub(context: Context) : AbstractView(context, 1)

class SubWrong(extra: Long, context: Context) : AbstractView(context, 1)

private class PrivateTop(context: Context, extra: Int) : TextureView(context)

class Outer {
    private class PrivateNested(context: Context, extra: Int) : View(context)
    class Nested(context: Context, extra: Int) : View(context)
    inner class Inner(context: Context, extra: Int) : View(context)
}

open class Base(context: Context, extra: Int) : TextView(context)

class Leaf(context: Context, extra: Int) : Base(context, extra)

class NotAView(context: Context, extra: Int)

class Wrapper(context: Context, extra: Int) : Comparable<Wrapper> {
    override fun compareTo(other: Wrapper) = 0
}

fun local(context: Context) {
    class LocalView(context: Context, extra: Int) : View(context)
    val anon = object : View(context) {}
}

object Singleton : View(null)
