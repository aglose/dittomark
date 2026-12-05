class A</* before */ T>
class B<T /* after */>
class C<T, /* between */ U>
class D<T /* before comma */, U>
class E<T, // eol after comma
    U>
class F<
    // own line
    T,
    /* own line block */
    U,
>
class G<
    T, // trailing
    U, /* trailing block */
>
class H<
    T
    // own line before close
>
class I<
    T,
    U // eol before close
>
class J<T : /* before bound */ Any>
class K<T /* before colon */ : Any>
class L<T : Any /* after bound */>
class M<out /* c */ T>
class N<out T /* c */>
class O<in /* c */ T, reified /* d */ U>
fun <T /* c */> p() {}
fun </* c */ T> q() {}
fun <T, /* c */ U> r() {}
fun <
    /** doc */
    T,
    /** doc */ U,
> s() {}
fun <@Suppress("x") /* c */ T> t() {}
fun <T> u() where T : /* c */ Any {}
interface V</* c */ T>
typealias W</* c */ T> = List<T>
val <T> List<T>.x get() = 1
val </* c */ T> List<T>.y get() = 1
fun < /* a */ T /* b */ > z() {}
fun <T> aa() where /* c */ T : Any {}
class BB<T> where T : Any /* c */ {}
class CC<
    T, // c
>
