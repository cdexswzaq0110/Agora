import json
import sys

from kb import answer, load_sections


def main():
    question = sys.argv[1] if len(sys.argv) > 1 else ""
    print(json.dumps(answer(question, load_sections("docs")), ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
