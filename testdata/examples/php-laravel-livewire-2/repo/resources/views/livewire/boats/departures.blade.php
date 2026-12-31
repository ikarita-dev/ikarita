<ul>
    @foreach ($boats as $boat)
        <li>{{ $boat->name }} <button wire:click="cancel({{ $boat->id }})">Cancel</button></li>
    @endforeach
</ul>
