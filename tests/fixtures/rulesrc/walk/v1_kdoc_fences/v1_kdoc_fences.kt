package a.b

/**
 * A fenced block, in 1.x closed by any three backticks or tildes alone on their line:
 * ```kotlin
 * val x = [notALink] `y`
 * ~~~
 * after the fence, [Link] is a link again.
 */
class Fenced

/**
 * Text ``` mid-line opens a block too, and the rest of the line is text.
 *   indented code
 * ~~~~ four tildes do not close
 * ```
 * @param p the parameter
 */
fun tilde(p: Int) {}

/**
```
no asterisks
```
 */
val bare = 1

/**
 * ```
 * a fence that is never closed
 */
val unclosed = 2

/**
 * ```
 *    ```
 * trailing blanks after the closing fence
 */
val trailing = 3

/** Two backticks `` are no fence, and one is text. */
val spans = 4
