package cases

// TODO: I need to fix this.
// FIXME: I need to fix this.
// STOPSHIP: I need to fix this.
// Banana.
// banana split
// BANANA SPLIT
// to express in the preview that it's not a normal TextView.
// STOPSHIP to express in the preview that it's not a normal TextView.
// REVIEW foo -> flag
//REVIEW foo -> flag
// review this
//  REVIEW two spaces
// REVIEW foo -> flag STOPSHIP
// foo STOPSHIP bar
// Preview will show up here.
// things to do
// things to  do
// a/b and a / b
//
// 
//  
//	tab
// 	tab after a space
// BUG: https://github.com/company/repo/issues/123 fine
// BUG: no link
// @author somebody
// trailing space 
// foo first
// not foo first
// ends with qux
// qux in the middle

class A {
    //  comment
    val a = 0
    // comment with space in between
    val b = 0
    /*
    * comment with space in between
    * comment with space in between
    */
    val c = 0
    /*
    *  comment
    */
    val d = 0
    /*
     * comment
     */
    val e = 0
    /*
     *  comment
     */
    val f = 0
    /*
         comment
     */
    val g = 0
    /*
  comment
     */
    val h = 0

    /*public*/ fun f1() {}
    fun f2() /*: String*/ {}
    fun f3(): String = /*error("foo")*/
        TODO()
    /**public*/ fun f4() {}
    fun f5() /**: String*/ {}
    fun f6(): String = /**error("foo")*/
        TODO()
}

/*
 * foo bar
 * baz qux
 */

/*
 * baz first
 * foo second
 */

/*
 * one
 * two
 */

/*
 * one
 * three
 */

/* one two */

/*
 * a
 *
 *
 *
 * b
 */

/*

 a

 */

/* */
/**/
/*  */
/*   */
/*** stars ***/
/* trailing space on the first line 
 * and on the second 
 */
/*
	tab indented
	second
 */
/*
 * to
 * do
 */
/* to do */
/*
 *     code in a block comment
 */

/**
 * foo bar
 * baz qux
 */
val k1 = 1

/**
 * one
 * two
 */
val k2 = 1

/** foo */
val k3 = 1

/**
 * a
 *
 *
 *
 * b
 */
val k4 = 1

/**
 * a
 *
 *
 * @param x
 */
val k5 = 1

/**
 * @see
 */
val k6 = 1

/**
 * Doc.
 *
 * @return
 */
val k7 = 1

/**
 * @suppress
 */
val k8 = 1

/**
 * @author somebody
 */
val k9 = 1

/** @author somebody */
val k10 = 1

/**@author somebody*/
val k11 = 1

/**
 * Text with a trailing space 
 * and more
 */
val k12 = 1

/**
 * Text.
 *
 *     code line one
 *       code line two
 *     code line three
 *
 * Text again.
 */
val k13 = 1

/**
 *     code right away
 *     second code line
 */
val k14 = 1

/**
 * Text.
 *     code after text is still text
 */
val k15 = 1

/**
 * ```
 *     code in a fence
 *   less indented
 * ```
 */
val k16 = 1

/**
 * ```kotlin
 * code in a fence
 *
 *
 *
 * after blank lines
 * ```
 * end
 */
val k17 = 1

/**
 * ~~~
 *     code in tildes
 * ~~~
 */
val k18 = 1

/**
 *	tab after the asterisk
 */
val k19 = 1

/**
 * Banana `banana split` and `BANANA
 * SPLIT` here.
 */
val k20 = 1

/**
 * foo
 * @property a foo
 * @constructor foo
 * qux
 */
class K21(val a: Int)

/**
 * to
 * do
 */
val k22 = 1

/**
 * - list
 *     - nested
 */
val k23 = 1

/**
 * REVIEW this
 *  review that
 * Preview
 */
val k24 = 1

/**

 foo after a blank line and no asterisk
 */
val k25 = 1

/** */
val k26 = 1

/**
 */
val k27 = 1

/**
 *
 */
val k28 = 1

/**
 * BUG: something
 * BUG: https://github.com/company/repo/issues/1
 */
val k29 = 1

/**
 * ````
 * ```
 *     code in a longer fence
 * ```
 * ````
 * end
 */
val k30 = 1

/**
 * ```
 *     unclosed fence
 */
val k31 = 1

/**
 * Text ``` not a fence
 *     code?
 */
val k32 = 1

/**
 * 1. item
 *
 *     continuation or code
 */
val k33 = 1

/**
 * Text.
 *
 * 	 tab then space
 *  	space then tab
 */
val k34 = 1

// Comment Ticket:234.
// Comment Ticket:123 Task:456 comment.
// Comment without one
// STOPSHIP Task
/* Comment
 * Ticket */
/* Comment
 * baz */
/** Comment Task */
val a1 = 1
/**
 * Comment
 * @param x Ticket
 */
val a2 = 1
/**
 * Comment
 * @property x Task
 */
val a3 = 1
// foo baz
// baz foo
// foo bar
// bar foo
