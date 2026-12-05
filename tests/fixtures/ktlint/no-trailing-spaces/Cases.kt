package a   
 
import b.C 
/**  
 * KDoc line with trailing  
 * tab then space 	 
 * space then tab 	
 *   
 * ```
 * code   
 * ```
 * @param x bar  
 */
fun f(x: Int) { 
    // eol comment  
    val y = 1 // trailing	
    /* block  
       second line 	 
       last */ 
    val s = """
        raw string keeps its spaces   
    """
    val t = "a  "  
	
    if (x > 0) {    

    }
    /** kdoc on a local */  
    val z = 2
}

class C {
  	
    fun g() = 1 /* c */  
}   
/*   
 */
   