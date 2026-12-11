package com.example.cfg

annotation class CfgSkip

class Plain

@Suppress("CfgAliasName")
class SuppressedByAlias

@CfgSkip
class Annotated

@Suppress("CfgSet:CfgClassReporter")
class SuppressedBySetAndId

@Suppress("CfgSet")
class SuppressedBySet

@Suppress("CfgDefaultAliasName")
class SuppressedByDefaultAlias
