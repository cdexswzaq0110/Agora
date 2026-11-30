def chunk_text(text, size, overlap=0):
    """Split text into chunks of at most `size` characters; consecutive chunks share `overlap` characters."""
    chunks = []
    start = 0
    while start + size < len(text):
        chunks.append(text[start:start + size])
        start += size - overlap
    return chunks
