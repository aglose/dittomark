val a: List<String /* after */> = listOf()
val b: List</* before */ String> = listOf()
val c: List<out /* in projection */ String> = listOf()
val d: List<out String /* after projection */> = listOf()
val e: Map<String, /* between */ Int> = mapOf()
val f: Map<String /* before comma */, Int> = mapOf()
val g: Map<String, // eol after comma
    Int> = mapOf()
val h: Map<
    // own line
    String,
    /* own line block */
    Int,
> = mapOf()
val i: Map<
    String, // trailing
    Int, /* trailing block */
> = mapOf()
val j: Map<
    String
    // own line before close
> = mapOf()
val k: Map<
    String,
    Int // eol before close
> = mapOf()
val l: List<in /* c */ String> = listOf()
val m: List<* /* star */> = listOf()
val n: List</* star */ *> = listOf()
val o: List<List</* nested */ String>> = listOf()
val p: List<List<String /* nested */>> = listOf()
val q: List<List<String> /* after nested */> = listOf()
val r: List<List<String>> /* after all */ = listOf()
val s = listOf</* call */ String>()
val t = listOf<String /* call */>()
val u: List<Pair<String, /* x */ Int>> = listOf()
val v: List<Pair<
    String, // c
    Int,
>> = listOf()
val w: List</** doc */ String> = listOf()
val x: List<String /** doc */> = listOf()
val y: List<
    /** doc on own line */
    String,
> = listOf()
fun <T> z(a: List</* c */ T>) {}
class C : List</* c */ String> by emptyList()
val aa: List<String> // eol after
    = listOf()
val bb: List< /* a */ String /* b */ > = listOf()
val cc = foo</* a */ Int, /* b */ String>()
