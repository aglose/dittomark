// reports a wrapper around a compiled composable

import com.example.dependency.CompiledContent

@Composable
fun Wrapper(content: CompiledContent, value: String) = content.Render(value)
