<form wire:submit.prevent="save">
    @foreach ($boats as $own)
        <option>{{ $own->name }}</option>
    @endforeach
</form>
