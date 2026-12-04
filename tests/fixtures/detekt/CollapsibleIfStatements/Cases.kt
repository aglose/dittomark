// Cases from detekt's CollapsibleIfStatementsSpec.

// --- case 1
fun f() {
    if (true) {
        if (1 == 1) {}
        // a comment
    }
}

// --- case 2
fun f() {
    if (true) {
        if (1 == 1) {
            if (2 == 2) {}
        }
        println()
    }
}

// --- case 3
fun f() {
    if (true) {}
    else if (1 == 1) {
        if (true) {}
    }
}

// --- case 4
fun f() {
    if (true) {
        if (1 == 1) {}
    } else {}
}

// --- case 5
fun f() {
    if (true) {
        if (1 == 1) {}
    } else if (false) {}
    else {}
}

// --- case 6
fun f() {
    if (true) {
        if (1 == 1) ;
        println()
    }
}

// --- case 7
fun f() {
    if (true) {
        if (1 == 1) {
        } else {}
    }
}

// --- case 8
fun f() {
    if (true) {
        if (1 == 1) {
        } else if (2 == 2) {}
    }
}
