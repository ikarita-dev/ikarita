<ul>
    @foreach ($tours as $tour)
        <li>{{ $tour->name }}</li>
    @endforeach
</ul>
