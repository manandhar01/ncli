import { SelectQueryBuilder } from 'typeorm';
import {
    ListConfigOptionsDto,
    OwnershipScope,
    ProcessCommonList,
} from '@lumivyatechnology/nest-core';
import { ItemCategoryListFilterDto } from '../dtos/item.category.list.filter.dto';
import { ItemCategoryEntity } from '../entities/item.category.entity';

export class ProcessItemCategoryList extends ProcessCommonList<ItemCategoryEntity> {
    protected entity: new () => ItemCategoryEntity = ItemCategoryEntity;
    protected payload: ItemCategoryListFilterDto;

    protected config: ListConfigOptionsDto<ItemCategoryEntity> = {
        searchableColumns: [],
        orderBy: 'created_at',
        orderDirection: 'DESC',
    };

    constructor(private readonly scope: OwnershipScope) {
        super();
    }

    async process(payload: ItemCategoryListFilterDto) {
        this.payload = { ...payload };
        return this.handle();
    }

    protected applyCustomFilters(qb: SelectQueryBuilder<ItemCategoryEntity>) {
        this.scope.applyTo(qb);
    }
}
