# Q1342: Should saving an attachment ask where, or keep writing beside the document?

Asked by round 2378 (review `doc/reviews/2378-attachments-and-collections-audit.md`, findings
A01, A02 and A04). This blocks nothing. Fix group G1 is needed under every option below.

## The situation

ISO 32000-2 §12.5.6.15 says activating a file attachment annotation "extracts the embedded file
and gives the user an opportunity to view it or store it in the file system". Today every host
writes the file into the open document's directory, under the name the document gave it, as soon
as the file is asked for. A click on any annotation that carries `/AF` counts as asking. No
host offers a location or a name.

## The options

1. **Offer, then ask where.** A click lists the files. Picking one opens the toolkit's save
   dialog, filled in with the cleaned name and the document's directory. This is the round's
   recommendation: the person chooses the location, so no rule about which directory is safe is
   needed.
2. **Offer, then write beside the document** under a fresh, cleaned name (`name (2).ext`), and say
   where it went. This keeps today's no-dialog behaviour and fixes the overwrite.
3. **Keep today's write-on-click**, with only G1's create-new writer and sanitiser.
