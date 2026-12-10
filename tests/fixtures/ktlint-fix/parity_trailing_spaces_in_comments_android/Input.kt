package test.pkg

/**
 * Doc with trailing spaces   
 *  
 * 
 * @param a the a  
 */
fun f(a: Int): Int {
    val x = 1   
    /* block trailing */   
    /* trailing in block   
       second line   
     */
    // trailing line comment   
    //   
	
    
    val s = """
        raw trailing   
    """
    return x // c  
}

/*
 * Dangling block  
 */  

/**
 * Dangling kdoc
 * 
 */

class K   
