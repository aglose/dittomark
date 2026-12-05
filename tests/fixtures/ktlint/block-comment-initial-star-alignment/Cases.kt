/*
 * ok at file start
 */

/*
  * one too far
 * ok
   * three too far
*/

/*
* none
 */

/*
	* tab
 */

/**
 * a doc comment is not checked
   * this either
 */
fun f() {
    /*
     * ok
     */
    /*
    * one short
      * one far
     * ok
     */
    val a = 1 /*
    * after code, indent of this line
    */
    val b = 2 /* single line * not a star line */
    /* first
       * second
     */
    foo(/*
     * in call
     */ 1)
    /*
     *a
     *  b
      *c
     */
    /*
     * *
     **
    */
}

class C {
    /*
        * deep
    */
    val x = """
        /*
          * in a string
        */
    """

    /*
     * after blank
	 * tab-led
     */
}

/* a
 * b
   c
 */
