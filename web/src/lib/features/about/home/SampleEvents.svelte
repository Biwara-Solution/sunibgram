<div role="img" aria-label="Two sample events">
  {#each [['8', 'Portfolio review night', 'Kemanggisan, 18:30'], ['10', 'Futsal open trial', 'Alam Sutera, 09:00']] as [day, title, text] (title)}
    <div class="sample-event">
      <span class="event-day">
        {day}
        <span>Jan</span>
      </span>
      <span class="event-title">
        {title}
        <span>{text}</span>
      </span>
    </div>
  {/each}
</div>
