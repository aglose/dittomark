package ignoredjava

class CompWrap(private val d: java.util.Comparator<Int>) : java.util.Comparator<Int> by d

class CompPartial(private val d: java.util.Comparator<Int>) : java.util.Comparator<Int> by d {
    override fun reversed(): java.util.Comparator<Int> = d.reversed()
}

class CharSeqWrap(private val d: java.lang.CharSequence) : java.lang.CharSequence by d

class FnWrap(private val d: java.util.function.Function<String, Int>) : java.util.function.Function<String, Int> by d

class PredWrap(private val d: java.util.function.Predicate<String>) : java.util.function.Predicate<String> by d

class ConsWrap(private val d: java.util.function.Consumer<String>) : java.util.function.Consumer<String> by d

class UnaryWrap(private val d: java.util.function.UnaryOperator<String>) : java.util.function.UnaryOperator<String> by d

class IterWrap(private val d: java.lang.Iterable<String>) : java.lang.Iterable<String> by d

interface SubComp<T> : java.util.Comparator<T>
class SubCompWrap(private val d: SubComp<String>) : SubComp<String> by d

interface SubOverride<T> : java.util.Comparator<T> {
    override fun reversed(): java.util.Comparator<T> = this
}
class SubOverrideWrap(private val d: SubOverride<String>) : SubOverride<String> by d

class CrossSubWrap(private val d: CrossSubPred<String>) : CrossSubPred<String> by d

val anonObj = object : java.util.function.Function<String, Int> by java.util.function.Function({ it.length }) {}

class KtCharSeq(private val d: CharSequence) : CharSequence by d

interface KtIface { fun f() {} }
class KtWrap(private val d: KtIface) : KtIface by d

class RunnableWrap(private val d: Runnable) : Runnable by d
