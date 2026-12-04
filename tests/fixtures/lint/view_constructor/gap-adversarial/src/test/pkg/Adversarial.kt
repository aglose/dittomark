package test.pkg

import android.content.Context
import android.util.AttributeSet
import android.view.View
import android.widget.*

typealias Ctx = Context
typealias Attrs = AttributeSet

// `Button` is this package's Java class, not android.widget.Button.
class NotAButton(context: Context, extra: Int) : Button(context, extra)

// A Java class of the package that is a view.
class FromJavaView(context: Context, extra: Int) : JavaView(context)

class Aliased(context: Ctx) : View(context)

class AliasedTwo(context: Ctx, attrs: Attrs?) : View(context, attrs)

class DefaultsNoOverloads(context: Context, attrs: AttributeSet? = null, defStyle: Int = 0) : View(context, attrs, defStyle)

class PrivateCtor private constructor(context: Context) : TextView(context)

data class DataView(val context2: Context, val n: Int) : View(context2)

class WithCompanion(context: Context, n: Int) : View(context) {
    companion object Named : View(null)
}

interface Holder {
    class InInterface(context: Context, n: Int) : View(context)
}

class Generic<T>(context: Context, n: T) : FrameLayout(context)

sealed class SealedView(context: Context) : View(context) {
    class Case(context: Context, n: Int) : SealedView(context)
}

class QualifiedInt(context: Context, attrs: AttributeSet?, style: kotlin.Int) : View(context, attrs, style)

class Fq(context: android.content.Context, n: Int) : android.view.View(context)
