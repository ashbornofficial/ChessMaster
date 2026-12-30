import 'package:flutter/services.dart';

/// Checks whether clipboard text looks like a valid 6-field chess FEN or PGN snippet.
String? detectClipboardChess(String text) {
  final trimmed = text.trim();
  if (trimmed.isEmpty || trimmed.length > 8192) return null;
  final fenPattern = RegExp(
    r'^([pnbrqkPNBRQK1-8]+/){7}[pnbrqkPNBRQK1-8]+\s+[wb]\s+(-|[KQkq]{1,4})\s+(-|[a-h][36])\s+\d+\s+\d+$',
  );
  if (fenPattern.hasMatch(trimmed)) return trimmed;
  if (trimmed.contains('[Event ') && trimmed.contains('1. ')) {
    return trimmed;
  }
  return null;
}

Future<String?> readClipboardChess() async {
  try {
    final data = await Clipboard.getData(Clipboard.kTextPlain);
    final raw = data?.text;
    if (raw == null) return null;
    return detectClipboardChess(raw);
  } catch (_) {
    return null;
  }
}
