package foo

// Unbackticked names outside the Basic Multilingual Plane: Java's
// Character.isLetterOrDigit(char) sees two surrogates and the renderer escapes them.
import u.𝒜.A
import u.b𝒜c.B
import v.𝒜
import v.`𝒜`
// Backticked names whose characters Java and Unicode's Alphabetic disagree on.
import u.`कि`.C
import u.`Ⓐ`.D
import u.`x²`.E
import u.`Ⅻ`.F
import u.`$a`.G
import u.`a$`.H
import u.`€`.I
import u.`_`.J
import u.`__`.K
import u.`ab`.`cd`.L
import u.`ʰ`.M
import u.`ǅ`.N
import u.`٣a`.O
import u.`a٣`.P
import u.allowed.Q
import u.`allowed`.R
import u.`typeof`.S
import u.`out`.T
import u.`ॡ`.U
import u.`ä`.V
import u.`a·b`.W
import u.`ⅰ`.X
import u.`ᐁ`.Y
import u.`a‿b`.Z
import u.`‿a`.ZA
import u.`aA`.ZB
import e.`-`
import e.`1`
import e.`Ab`.*
import e./** doc */b.c
import e.b/**/.c

class Foo
