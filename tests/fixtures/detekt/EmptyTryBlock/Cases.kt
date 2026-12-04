package cases

fun tries() {
    try {} finally {}
    try { } catch (e: Exception) { } finally { }
    try {
    } finally {
    }
    try { /* c */ } finally { // c
    }
    try { a() } finally { b() }
    try { ; } finally { ; }
    try { a() } catch (e: Exception) { b() }
    try {} catch (e: Exception) { b() }
    val x = try {} catch (e: Exception) {} finally {}
    try { try {} finally {} } finally { try {} finally {} }
    try
    {
    }
    finally
    {
    }
    try {{}} finally {{}}
}

fun expression() = try {} finally {}

val inLambda = { try {} finally {} }
