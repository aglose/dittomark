package cfg

annotation class Skip

class Reported

@Suppress("Plain")
class SuppressedById

@Suppress("Cfg")
class SuppressedBySet

@Suppress("Cfg:Plain")
class SuppressedBySetColonId

@Suppress("Cfg.Plain")
class SuppressedBySetDotId

@Suppress("detekt.Plain")
class SuppressedWithDetektPrefix

@Suppress("all")
class SuppressedAll

@Suppress("Unrelated", "Plain")
class SuppressedAmongOthers

@Suppress("AliasName")
class SuppressedByAlias

@Suppress("Unrelated")
class NotSuppressed

@SuppressWarnings("Plain")
class SuppressedWarnings

@Skip
class Annotated

class Outer {
    @Suppress("Plain")
    class InnerSuppressed

    class InnerNotSuppressed
}
