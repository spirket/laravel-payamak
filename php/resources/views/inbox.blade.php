<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<meta http-equiv="refresh" content="5">
<title>Text messages</title>
<style>
:root { color-scheme: light dark; --line: light-dark(#e2e2de, #34342f); --muted: light-dark(#66665f, #a3a39a); }
body { margin: 0 auto; max-width: 44rem; padding: 2rem 1rem; font: 1rem/1.7 system-ui, Tahoma, sans-serif; background: light-dark(#fafaf8, #181816); color: light-dark(#1c1c1a, #ededea); }
h1 { font-size: 1.25rem; margin: 0 0 1rem; }
ul { list-style: none; margin: 0; padding: 0; }
li { padding: 1rem 0; border-top: 1px solid var(--line); overflow-wrap: anywhere; }
p { margin: 0; }
.about, .empty { color: var(--muted); font-size: .875rem; }
.about { display: flex; flex-wrap: wrap; gap: 0 1rem; }
.text { white-space: pre-wrap; }
.failed, .unconfirmed { color: light-dark(#a3271b, #ff9b8f); }
</style>
</head>
<body>
<h1>Text messages</h1>
@if ($messages->isEmpty())
<p class="empty">No messages yet. They appear here when the application sends one.</p>
@else
<ul>
@foreach ($messages as $message)
<li>
<p class="about"><strong>{{ $message->to }}</strong><span class="{{ $message->status }}">{{ $message->status }}</span>@if ($message->provider)<span>{{ $message->provider }}</span>@endif
@if ($message->voice ?? false)<span>voice call</span>@endif<time>{{ $message->created_at }} UTC</time></p>
@if ($message->text)<p class="text" dir="auto">{{ $message->text }}</p>@endif
@if ($message->template)<p>Template <strong>{{ $message->template }}</strong></p>@endif
@if ($message->vars)<p class="text" dir="auto">{{ $message->vars }}</p>@endif
@if ($message->error)<p class="failed">{{ $message->error }}</p>@endif
</li>
@endforeach
</ul>
@endif
</body>
</html>
