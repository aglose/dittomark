class Cases {
    var a: Int = 0
        get () = field
        set (value) {
            field = value
        }
    var b: Int = 0
        get() = field
        private set(value) {
            field = value
        }
    var c: Int = 0
        private set
    var d: Int = 0
        @Synchronized get () = field

    fun f(x: Int) {
        if(x > 0) {}
        if (x > 0) {} else{}
        if (x > 0) {
        }
        else {
        }
        if (x > 0) {
        } // c
        else {
        }
        if (x > 0) 1
        else 2
        if (x > 0) {
        } else if (x < 0) {
        }
        else {}
        for(i in 0..x) {}
        while(x > 0) {}
        do{
        } while(x > 0)
        do {
        }
        while (x > 0)
        try{
        } catch(e: Exception) {
        } finally{
        }
        try {
        }
        catch (e: Exception) {
        }
        finally {
        }
        val w = when(x) {
            1 -> 0
            else->1
        }
        val v = when {
            x > 0 -> {
            }
            else -> 2
        }
        val u = if (x > 0) { 1 }
        else { 2 }
        val l = listOf(1).map {
            it
        }
        val `if` = 1
        val s = "if(x) else{"
    }
}

/**
 * KDoc: if(x) and [if] else{.
 */
fun g() {
    val r = try { 1 }
    catch (e: Exception) { 2 }
}
