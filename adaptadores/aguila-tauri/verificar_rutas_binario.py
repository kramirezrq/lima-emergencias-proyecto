"""Release gate: search actual PE bytes, including wide strings. No path stripping or editing."""
import argparse, hashlib, json
from pathlib import Path


def revisar(path):
    data = Path(path).read_bytes()
    findings = []
    for text in ['/home', '\\home']:
        for encoding in ['utf-8', 'utf-16-le', 'utf-16-be']:
            needle = text.encode(encoding)
            lower = data.lower()
            at = lower.find(needle)
            count = lower.count(needle)
            if count:
                findings.append({'prefix': text, 'encoding': encoding, 'count': count, 'first_offset': at})
    return {'file': Path(path).name, 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest(),
            'findings': findings, 'clean': not findings}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary')
    parser.add_argument('--negative-control', action='store_true')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    result = revisar(args.binary)
    result['negative_control'] = args.negative_control
    args.output.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result))
    return 0 if result['clean'] != args.negative_control else 1


if __name__ == '__main__':
    raise SystemExit(main())
