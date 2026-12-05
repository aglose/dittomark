package  a

import  b.C  // comment after two spaces
/**  
 * KDoc  line with  inner  spaces  
 * @param  x  aligned  description  
 * @param y    aligned
 * @return  the  thing
 *   
 * ```
 *   code  block   
 * ```
 *
 * @see   Foo
 */
fun  f(x:  Int)  {  
    val y  =  1   // trailing
    val z = 1 + /*  c  */  2
    val s = "a  b   c"
    when  (x)  {
        1    -> 2
        else  -> 3
    }
}

class C  {
    val a = 1  
	
    fun g() = 1		// tabs
}
/**
   * misaligned  
   */
val k = 1 /** odd  */  
/**
 * text
 *
 *     @code  indented
 * ```
 * @fenced  x
 * ```
 * text @inline  x
 *@nospace  x
   @noasterisk  x
 * @param  [x]  y
 * @throws  IOException  z
 * @return	  tabbed
 * @since  
 */
fun kdocTags() {}
