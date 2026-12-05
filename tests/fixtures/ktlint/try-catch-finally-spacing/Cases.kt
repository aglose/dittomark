fun ok() {
    try {
        foo()
    } catch (e: Exception) {
        bar()
    } finally {
        baz()
    }
}

fun oneLine() {
    try { foo() } catch (e: Exception) { bar() } finally { baz() }
}

fun emptyBlocks() {
    try {} catch (e: Exception) {} finally {}
    try {
    } catch (e: Exception) {
    } finally {
    }
}

fun newlineBeforeCatch() {
    try {
        foo()
    }
    catch (e: Exception) {
        bar()
    }
    finally {
        baz()
    }
}

fun noSpace() {
    try {
        foo()
    }catch (e: Exception) {
        bar()
    }finally {
        baz()
    }
}

fun twoSpaces() {
    try {
        foo()
    }  catch (e: Exception) {
        bar()
    }   finally {
        baz()
    }
}

fun comments() {
    try { // after brace
        foo()
    } // before catch
    catch (e: Exception) {
        // alone
        bar()
    } /* before finally */ finally {
        baz() // trailing
    }
}

fun commentsInside() {
    try /* after try */ {
        foo()
    } catch /* after catch */ (e: Exception) {
        bar()
    } catch (e: Exception) /* before block */ {
        bar()
    } finally /* after finally */ {
        baz()
    }
}

fun commentsAtBraces() {
    try {/* c */
        foo()
    } catch (e: Exception) {
        bar() /* c */}
    try {
        foo()
        /* c */
    } catch (e: Exception) {
        /* c */ bar()
    }
}

fun doc() {
    try {
        /** doc */
        val x = 1
    } catch (e: Exception) {
        /** doc */ val y = 2
    }
    try {/** doc */
        val x = 1
    } catch (e: Exception) {
        val y = 2 /** doc */}
}

fun expression() {
    val x = try { foo() } catch (e: Exception) { null }
    val y = try {
        foo()
    } catch (e: Exception) {
        null
    }
    foo(try { 1 } catch (e: Exception) { 2 })
}

fun multipleCatch() {
    try {
        foo()
    } catch (e: IOException) {
        bar()
    } catch (e: Exception) {
        bar()
    }
    catch (e: Throwable) { bar() }
}

fun nested() {
    try {
        try { foo() } finally { bar() }
    } finally {
        baz()
    }
}

fun notTry() {
    if (a) { foo() } else { bar() }
    run { foo() }
    val f = { foo() }
}
