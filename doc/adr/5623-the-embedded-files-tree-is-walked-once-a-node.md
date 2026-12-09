# 5623 — The embedded files tree is walked once a node

Session 2677. Status: **accepted**. Context: review 2500 finding W08; ISO 32000-2 §7.9.6.

## Context

`archive/sites.rs`'s `holding` finds the name-tree nodes whose `/Names` name a removed file. It
recursed into every `/EmbeddedFiles` and `/Kids` element with a depth bound of 64 and no record of
what it had entered, so a tree naming one node twice at every level is walked once a path.

## Decision

The walk is a `Holding` with a set of node objects entered, and enters each once. Nothing it
records depends on the way in: a node object is its own owner, and the nodes written inside it are
reached only through it. The depth bound stays for nodes written directly into their parent.

## Consequences

`sites::tests::a_name_tree_naming_each_kid_twice_is_walked_once_a_node` counts the steps over
twenty doubled levels (a million paths) and finds the leaf.
