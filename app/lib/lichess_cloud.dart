import 'dart:convert';
import 'dart:io';

/// Strictly opt-in Lichess Cloud Eval client. OFF by default (offline-first).
/// Falls back silently to null on timeout, 404, or offline errors.
Future<List<Map<String, dynamic>>?> fetchLichessCloudEval(
  String fen, {
  int multiPv = 3,
}) async {
  final client = HttpClient()
    ..connectionTimeout = const Duration(seconds: 3)
    ..userAgent = 'ChessMaster-cloud-eval';
  try {
    final uri = Uri.https('lichess.org', '/api/cloud-eval', {
      'fen': fen,
      'multiPv': '${multiPv.clamp(1, 5)}',
    });
    final req = await client.getUrl(uri);
    req.headers.set(HttpHeaders.acceptHeader, 'application/json');
    final res = await req.close().timeout(const Duration(seconds: 3));
    if (res.statusCode != HttpStatus.ok) {
      await res.drain<void>();
      return null;
    }
    final bytes = <int>[];
    await for (final chunk in res.timeout(const Duration(seconds: 3))) {
      bytes.addAll(chunk);
      if (bytes.length > 128 * 1024) return null;
    }
    final json = jsonDecode(utf8.decode(bytes)) as Map<String, dynamic>;
    final depth = (json['depth'] as num?)?.toInt() ?? 0;
    final pvs = (json['pvs'] as List?) ?? const [];
    final out = <Map<String, dynamic>>[];
    for (var i = 0; i < pvs.length; i++) {
      final entry = pvs[i] as Map;
      final moves = ((entry['moves'] as String?) ?? '')
          .split(' ')
          .where((m) => m.isNotEmpty)
          .toList();
      if (moves.isEmpty) continue;
      final score = entry.containsKey('mate')
          ? {'kind': 'mate', 'value': (entry['mate'] as num).toInt()}
          : {'kind': 'cp', 'value': (entry['cp'] as num? ?? 0).toInt()};
      out.add({
        'rank': i + 1,
        'move': moves.first,
        'pv': moves,
        'score': score,
        'depth': depth,
        'cloud': true,
      });
    }
    return out.isEmpty ? null : out;
  } catch (_) {
    return null;
  } finally {
    client.close(force: true);
  }
}
