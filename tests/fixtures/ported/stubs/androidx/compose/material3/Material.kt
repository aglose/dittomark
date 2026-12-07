// Stand-ins for the library declarations the rules resolve to, so that the fixture needs no
// classpath. In a real project they come from the libraries.
package androidx.compose.material3

fun Button(onClick: () -> Unit, content: () -> Unit) {}

fun OutlinedButton(onClick: () -> Unit, content: () -> Unit) {}

fun Text(text: String) {}
