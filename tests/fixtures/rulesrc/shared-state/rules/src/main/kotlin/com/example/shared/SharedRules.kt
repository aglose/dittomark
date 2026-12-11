package com.example.shared

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtClass

class SharedProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Shared")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(::Alias, ::Helper, ::CompObj, ::Queue, ::EnumVar, ::LazyList, ::Reader, ::Frozen, ::PerInstance),
    )
}

private val seenAlias = mutableSetOf<String>()
private val seenHelper = mutableSetOf<String>()
private val queue = mutableListOf("q1", "q2", "q3", "q4")
private val lazyNames by lazy { mutableListOf<String>() }

private fun remember(set: MutableSet<String>, name: String): Boolean = set.add(name)

/** Changes a top-level set through a local alias. */
class Alias(config: Config) : Rule(config, "a") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        val s = seenAlias
        if (s.add(klass.name.orEmpty())) report(Finding(Entity.atName(klass), "first ${klass.name}"))
    }
}

/** Changes a top-level set in a helper function. */
class Helper(config: Config) : Rule(config, "b") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        if (remember(seenHelper, klass.name.orEmpty())) report(Finding(Entity.atName(klass), "first ${klass.name}"))
    }
}

class NameBox {
    private val items = mutableListOf<String>()

    fun remember(x: String): Boolean = if (x in items) false else {
        items.add(x)
        true
    }
}

/** A companion's object changes its own state. */
class CompObj(config: Config) : Rule(config, "c") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        if (box.remember(klass.name.orEmpty())) report(Finding(Entity.atName(klass), "first ${klass.name}"))
    }

    companion object {
        private val box = NameBox()
    }
}

/** A mutator the syntax check did not list. */
class Queue(config: Config) : Rule(config, "d") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        report(Finding(Entity.atName(klass), "q ${queue.removeFirstOrNull()}"))
    }
}

enum class Mode {
    A,
    B;

    var hits = 0
}

/** An enum entry's `var`. */
class EnumVar(config: Config) : Rule(config, "e") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        Mode.A.hits = Mode.A.hits + 1
        report(Finding(Entity.atName(klass), "hits ${Mode.A.hits}"))
    }
}

/** A `lazy` top-level list. */
class LazyList(config: Config) : Rule(config, "f") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        val names = lazyNames
        names.add(klass.name.orEmpty())
        report(Finding(Entity.atName(klass), "seen ${lazyNames.size}"))
    }
}

/** Reads a set another rule changes. */
class Reader(config: Config) : Rule(config, "g") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        report(Finding(Entity.atName(klass), "reader ${seenAlias.size}"))
    }
}

private val KNOWN = setOf("Dup", "Other")
private val SIZES = mapOf("Dup" to 3, "Other" to 5)
private val PATTERN by lazy { Regex("^D") }
private val SHOUT = listOf("Dup", "Other", "Third").associateWith { it.uppercase() }

object Names {
    val all = listOf("Dup", "Third")

    fun describe(n: String) = if (n in all) "listed" else "unlisted"
}

enum class Kind(val label: String) {
    KNOWN_KIND("known"),
    OTHER_KIND("other"),
}

/** Reads state nothing changes: runs. */
class Frozen(config: Config) : Rule(config, "h") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        val n = klass.name.orEmpty()
        val kind = if (n in KNOWN) Kind.KNOWN_KIND else Kind.OTHER_KIND
        val size = SIZES[n] ?: 0
        val p = PATTERN.containsMatchIn(n)
        report(Finding(Entity.atName(klass), "$n ${kind.label} $size $p ${Names.describe(n)} ${SHOUT[n]} ${Names.all.size} $PREFIX"))
    }

    companion object {
        private const val PREFIX = "frozen"
    }
}

/** Per-instance state: a fresh instance per file in detekt too. */
class PerInstance(config: Config) : Rule(config, "i") {
    private val seen = mutableSetOf<String>()
    private var count = 0

    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        count++
        if (seen.add(klass.name.orEmpty())) report(Finding(Entity.atName(klass), "instance ${klass.name} $count"))
    }
}
