package cases

fun respond(content: String, status: Int) {}
fun redirect(accessToken: String, refreshToken: String) {
	respond(
		content = """
			{
			    "access_token": "${accessToken}",
			    "token_type": "fake_token_type",
			    "expires_in": 3600,
			    "refresh_token": "${refreshToken}"
			}
		""".trimIndent(),
		status = 302
	)
}

val one = """
 Hello world!
""".trimIndent()

val none = """
Hello world!
""".trimIndent()

val four = """
    Hello world!
""".trimIndent()

val two =
  """
   Hello world!
    How are you?
  """.trimIndent()

val closing =
  """
   Hello world!
   """.trimIndent()
