// Issues 40 and 62: an enum entry takes its `,` and `;`; so does a declaration without a body.
enum class E {
    A,
    B,
    ;
    val a = 1
}
enum class F { A, B; }
enum class G { A }
fun f() = Unit;
fun g();
typealias T = Int;
val p = 1
;
class K { val q = 2; fun h() {}; }
