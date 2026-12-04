package nt3

class A {
    /**
	 *	@param	x doc
     */
    @Suppress("NoTabs")
    fun f(x: Int) {}

    @Suppress("NoTabs")
    fun g(
        /**	@param	y */
        y: Int,
    ) {
        /** local	
	 *	@see	x */
        val l = 1
        /** free	
	 *	@see	x */
    }

    fun h(
        /**	
	 *	@see	y */
        @Suppress("NoTabs") y: Int,
    ) {
        /** local	
	 *	@see	x */
        @Suppress("NoTabs") val l = 1
        val m = 1 /**	
	 *	@see	x */
        @Suppress("NoTabs") val n = { /**	
	 *	@see	x */ it: Int -> it }
    }
    @Suppress("NoTabs")
    val p = 1 /**	
	 *	@see	trailing doc */
    val q = 2
}
