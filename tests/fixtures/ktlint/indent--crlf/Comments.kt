/*
 * header
 */
package indent.comments

/**
 * Good.
 */
class A

/**
* No space.
*/
class A1

/**
  * Two spaces.
  */
class A2

/**
 * Mixed.
   * three
* zero
 */
class A3

/**
 text without asterisk
     indented text
 */
class A4

/** single */
class A5

/**
 * end on the last line of text */
class A6

/** start with text
 * second
 */
class A7

/**
 *
 */
class A8

/**
 * @param a first
 *   continued
 * @return [A9]
 *
 * ```
 * code
 *     indented
 * ```
 */
class A9

class B {
    /**
     * Good.
     */
    val a = 1

    /**
    * No space.
    */
    val b = 1

    /**
      * Two spaces.
      */
    val c = 1

  /**
   * Shifted.
   */
    val d = 1

        /**
         * Shifted right.
         */
    val e = 1

    /**
     * Doc.
     */
  val f = 1

    /**
 * Outdented.
 */
    val g = 1

    /*
     * Block.
     */
    val h = 1

    /*
    * Block.
    */
    val i = 1

  /*
   * Block shifted.
   */
    val j = 1

    /*
 * Block outdented.
 */
    val k = 1

  /* single line block shifted */
    val l = 1

        /* single line block shifted right */
    val m = 1

    // eol
    val n = 1

  // eol shifted
    val o = 1

        // eol shifted right
    val p = 1

// eol at the start of the line
    val q = 1

/* block at the start of the line */
    val r = 1

/**
 * Doc at the start of the line.
 */
    val s = 1

    val t = 1 // trailing
    val u = 1 /* trailing */
    val v = /* inner */ 1
    val w = 1 /*
        multi-line trailing
    */
    val x = /*
        multi
    */ 1
}

fun comments(a: Int) {
    // first
    println()
      // shifted
    println()
    /* block */
    println()
  /* block shifted */
    println()
    /*
     * multi
     */
    println()
        /*
         * multi shifted
         */
    println()
    /* block */ println()
  /* block shifted */ println()
    /*
     * multi
     */ println()
        /*
         * multi shifted
         */ println()
    foo(
        // comment
        1,
          // shifted
        2,
        /* block */
        3,
      /* shifted */
        4,
        /*
         * multi
         */
        5,
            /*
             * multi shifted
             */
        6,
// at line start
        7,
    )
    foo
        // comment
        .bar()
        /* block */
        .baz()
      // shifted
        .qux()
    val x = a +
        // comment
        a +
      // shifted
        a
    val y =
        // comment
        1
    val z = // comment
        1
    val w = /* block */
        1
    val v =
      // shifted
        1
    if (a == 1) {
        // only comment
    }
    if (a == 1) {
      // shifted only comment
    }
    if (a == 1) {
        println()
        // last
    }
    if (a == 1) {
        println()
    // last outdented
    }
    if (a == 1) {
        println()
            // last shifted
    }
    if (a == 1) {
        println()
    } // after
    // between
    else {
        println()
    }
    when (a) {
        // first
        1 -> println()
      // shifted
        else -> println()
    }
    /** doc on a statement */
    println()
      /** shifted doc on a statement */
    println()
    /**
     * Doc on a local.
     */
    val local = 1
        /**
          * Shifted doc on a local.
          */
    val local2 = 1
}

class C(
    // comment
    val a: Int,
  // shifted
    val b: Int,
    /** doc */
    val c: Int,
      /** shifted doc */
    val d: Int,
    /**
     * Doc.
     */
    val e: Int,
        /**
         * Shifted doc.
         */
    val f: Int,
    val g: Int, // trailing
    // last
)

enum class E {
    // comment
    A,

    /** doc */
    B,

  /**
   * Shifted doc.
   */
    C,
    // last
}

/**
 * Doc on a function.
 */
// then a comment
/* and a block */
fun documented() {
}

/**
	* tab before the asterisk
	*/
fun tabbed() {
}

	/**
	 * Tab-indented doc.
	 */
fun tabbed2() {
}

class D {
	/**
	 * Tab-indented doc in a class.
	 */
	val a = 1

	// tab-indented comment
	val b = 1

	/* tab-indented block */
	val c = 1

	/*
	 * Tab-indented multi-line block.
	 */
	val d = 1
}

/** [link
 * across lines] */
class F

/**
 * @see [
 *   link]
 */
class G
// trailing comment at the end of the file
